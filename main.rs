use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use rand::RngExt;
use std::{
    collections::{HashMap, VecDeque},
    io::{self, Write},
    time::{Duration, Instant},
};

struct TerminalGuard;

impl TerminalGuard {
    fn new() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = execute!(stdout, cursor::Show, terminal::LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

enum MenuChoice {
    Snake,
    Dodger,
    GuessNumber,
    Tetris,
    Minesweeper,
    Wordle,
    Quit,
}

fn main() -> io::Result<()> {
    let _guard = TerminalGuard::new()?;
    let mut stdout = io::stdout();

    loop {
        match run_menu(&mut stdout)? {
            MenuChoice::Snake => run_snake(&mut stdout)?,
            MenuChoice::Dodger => run_dodger(&mut stdout)?,
            MenuChoice::GuessNumber => run_guess_number(&mut stdout)?,
            MenuChoice::Tetris => run_tetris(&mut stdout)?,
            MenuChoice::Minesweeper => run_minesweeper(&mut stdout)?,
            MenuChoice::Wordle => run_wordle(&mut stdout)?,
            MenuChoice::Quit => break,
        }
    }

    Ok(())
}

// ==========================================
// 1. INTERACTIVE LAUNCHER MENU
// ==========================================
fn run_menu(stdout: &mut io::Stdout) -> io::Result<MenuChoice> {
    let items = [
        "1. Snake",
        "2. Dodger",
        "3. Guess the Number",
        "4. Tetris",
        "5. Minesweeper",
        "6. Wordle",
        "Quit",
    ];
    let mut selected = 0usize;

    loop {
        execute!(
            stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(2, 1),
            SetForegroundColor(Color::Cyan),
            Print("=== RUST CLI GAMES LIBRARY ==="),
            ResetColor,
            cursor::MoveTo(2, 3),
            Print("Use UP/DOWN arrows and ENTER to launch a game:")
        )?;

        for (i, item) in items.iter().enumerate() {
            execute!(stdout, cursor::MoveTo(4, 5 + i as u16))?;
            if i == selected {
                execute!(
                    stdout,
                    SetForegroundColor(Color::Green),
                    Print(format!("> {}", item)),
                    ResetColor
                )?;
            } else {
                execute!(stdout, Print(format!("  {}", item)))?;
            }
        }
        stdout.flush()?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Up | KeyCode::Char('w') => {
                    selected = if selected == 0 {
                        items.len() - 1
                    } else {
                        selected - 1
                    };
                }
                KeyCode::Down | KeyCode::Char('s') => {
                    selected = (selected + 1) % items.len();
                }
                KeyCode::Enter => {
                    return Ok(match selected {
                        0 => MenuChoice::Snake,
                        1 => MenuChoice::Dodger,
                        2 => MenuChoice::GuessNumber,
                        3 => MenuChoice::Tetris,
                        4 => MenuChoice::Minesweeper,
                        5 => MenuChoice::Wordle,
                        _ => MenuChoice::Quit,
                    });
                }
                KeyCode::Char('q') | KeyCode::Esc => return Ok(MenuChoice::Quit),
                _ => {}
            }
        }
    }
}

// ==========================================
// 2. GAME ONE: SNAKE
// ==========================================
#[derive(Clone, Copy, PartialEq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

fn run_snake(stdout: &mut io::Stdout) -> io::Result<()> {
    let width: u16 = 32;
    let height: u16 = 16;
    let mut rng = rand::rng();

    let mut snake: VecDeque<(u16, u16)> = VecDeque::from([(10, 8), (9, 8), (8, 8)]);
    let mut dir = Dir::Right;
    let mut food = (
        rng.random_range(1..width - 1),
        rng.random_range(1..height - 1),
    );
    let mut score = 0u32;
    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(110);

    loop {
        if event::poll(Duration::from_millis(10))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Up | KeyCode::Char('w') if dir != Dir::Down => dir = Dir::Up,
                        KeyCode::Down | KeyCode::Char('s') if dir != Dir::Up => dir = Dir::Down,
                        KeyCode::Left | KeyCode::Char('a') if dir != Dir::Right => dir = Dir::Left,
                        KeyCode::Right | KeyCode::Char('d') if dir != Dir::Left => {
                            dir = Dir::Right
                        }
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = Instant::now();
            let (hx, hy) = snake[0];
            let next = match dir {
                Dir::Up => (hx, hy.saturating_sub(1)),
                Dir::Down => (hx, hy + 1),
                Dir::Left => (hx.saturating_sub(1), hy),
                Dir::Right => (hx + 1, hy),
            };

            if next.0 == 0
                || next.0 >= width - 1
                || next.1 == 0
                || next.1 >= height - 1
                || snake.contains(&next)
            {
                show_game_over(stdout, "SNAKE", score)?;
                return Ok(());
            }

            snake.push_front(next);
            if next == food {
                score += 10;
                loop {
                    let candidate = (
                        rng.random_range(1..width - 1),
                        rng.random_range(1..height - 1),
                    );
                    if !snake.contains(&candidate) {
                        food = candidate;
                        break;
                    }
                }
            } else {
                snake.pop_back();
            }

            execute!(
                stdout,
                terminal::Clear(ClearType::All),
                cursor::MoveTo(2, 0),
                Print(format!(
                    "SNAKE | Score: {} | WASD/Arrows to move | Q to quit",
                    score
                ))
            )?;

            for y in 0..height {
                execute!(stdout, cursor::MoveTo(2, y + 2))?;
                for x in 0..width {
                    if x == 0 || x == width - 1 || y == 0 || y == height - 1 {
                        execute!(stdout, Print("#"))?;
                    } else if (x, y) == snake[0] {
                        execute!(
                            stdout,
                            SetForegroundColor(Color::Green),
                            Print("@"),
                            ResetColor
                        )?;
                    } else if snake.contains(&(x, y)) {
                        execute!(
                            stdout,
                            SetForegroundColor(Color::Green),
                            Print("o"),
                            ResetColor
                        )?;
                    } else if (x, y) == food {
                        execute!(
                            stdout,
                            SetForegroundColor(Color::Red),
                            Print("*"),
                            ResetColor
                        )?;
                    } else {
                        execute!(stdout, Print(" "))?;
                    }
                }
            }
            stdout.flush()?;
        }
    }
}

// ==========================================
// 3. GAME TWO: DODGER
// ==========================================
fn run_dodger(stdout: &mut io::Stdout) -> io::Result<()> {
    let width: u16 = 30;
    let height: u16 = 16;
    let mut player_x: u16 = width / 2;
    let mut obstacles: Vec<(u16, u16)> = Vec::new();
    let mut score = 0u32;
    let mut rng = rand::rng();
    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(80);

    loop {
        if event::poll(Duration::from_millis(10))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Left | KeyCode::Char('a') if player_x > 1 => player_x -= 1,
                        KeyCode::Right | KeyCode::Char('d') if player_x < width - 2 => {
                            player_x += 1
                        }
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = Instant::now();
            score += 1;

            if rng.random_bool(0.35) {
                obstacles.push((rng.random_range(1..width - 1), 1));
            }

            for obs in &mut obstacles {
                obs.1 += 1;
            }
            obstacles.retain(|&(_, y)| y < height - 1);

            if obstacles.contains(&(player_x, height - 2)) {
                show_game_over(stdout, "DODGER", score)?;
                return Ok(());
            }

            execute!(
                stdout,
                terminal::Clear(ClearType::All),
                cursor::MoveTo(2, 0),
                Print(format!(
                    "DODGER | Score: {} | A/D or Left/Right | Q to quit",
                    score
                ))
            )?;

            for y in 0..height {
                execute!(stdout, cursor::MoveTo(2, y + 2))?;
                for x in 0..width {
                    if x == 0 || x == width - 1 || y == 0 || y == height - 1 {
                        execute!(stdout, Print("#"))?;
                    } else if x == player_x && y == height - 2 {
                        execute!(
                            stdout,
                            SetForegroundColor(Color::Cyan),
                            Print("A"),
                            ResetColor
                        )?;
                    } else if obstacles.contains(&(x, y)) {
                        execute!(
                            stdout,
                            SetForegroundColor(Color::Yellow),
                            Print("V"),
                            ResetColor
                        )?;
                    } else {
                        execute!(stdout, Print(" "))?;
                    }
                }
            }
            stdout.flush()?;
        }
    }
}

// ==========================================
// 4. GAME THREE: GUESS THE NUMBER
// ==========================================
fn run_guess_number(stdout: &mut io::Stdout) -> io::Result<()> {
    let secret: u32 = rand::random_range(1..=100);
    let mut input = String::new();
    let mut feedback = String::from("Guess a number between 1 and 100.");
    let mut attempts = 0u32;

    loop {
        execute!(
            stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(2, 1),
            SetForegroundColor(Color::Magenta),
            Print("=== GUESS THE NUMBER ==="),
            ResetColor,
            cursor::MoveTo(2, 3),
            Print(&feedback),
            cursor::MoveTo(2, 5),
            Print(format!("Attempts: {} | Your guess: {}_", attempts, input)),
            cursor::MoveTo(2, 7),
            Print("Type digits, ENTER to submit, ESC to return to menu.")
        )?;
        stdout.flush()?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char(c) if c.is_ascii_digit() && input.len() < 3 => input.push(c),
                KeyCode::Backspace => {
                    input.pop();
                }
                KeyCode::Enter => {
                    if let Ok(guess) = input.parse::<u32>() {
                        attempts += 1;
                        if guess < secret {
                            feedback = format!("{} is too LOW! Try again.", guess);
                        } else if guess > secret {
                            feedback = format!("{} is too HIGH! Try again.", guess);
                        } else {
                            let score = 100u32.saturating_sub((attempts - 1) * 10);
                            show_game_over(stdout, "GUESS THE NUMBER", score)?;
                            return Ok(());
                        }
                    }
                    input.clear();
                }
                KeyCode::Esc => return Ok(()),
                _ => {}
            }
        }
    }
}

// ==========================================
// 5. GAME FOUR: TETRIS
// ==========================================
const TETRIS_W: usize = 10;
const TETRIS_H: usize = 20;

const TETROMINOES: [[[(i32, i32); 4]; 4]; 7] = [
    // I
    [
        [(0, 1), (1, 1), (2, 1), (3, 1)],
        [(2, 0), (2, 1), (2, 2), (2, 3)],
        [(0, 2), (1, 2), (2, 2), (3, 2)],
        [(1, 0), (1, 1), (1, 2), (1, 3)],
    ],
    // O
    [
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
    ],
    // T
    [
        [(1, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (1, 1), (2, 1), (1, 2)],
        [(0, 1), (1, 1), (2, 1), (1, 2)],
        [(1, 0), (0, 1), (1, 1), (1, 2)],
    ],
    // S
    [
        [(1, 0), (2, 0), (0, 1), (1, 1)],
        [(1, 0), (1, 1), (2, 1), (2, 2)],
        [(1, 1), (2, 1), (0, 2), (1, 2)],
        [(0, 0), (0, 1), (1, 1), (1, 2)],
    ],
    // Z
    [
        [(0, 0), (1, 0), (1, 1), (2, 1)],
        [(2, 0), (1, 1), (2, 1), (1, 2)],
        [(0, 1), (1, 1), (1, 2), (2, 2)],
        [(1, 0), (0, 1), (1, 1), (0, 2)],
    ],
    // J
    [
        [(0, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (1, 2)],
        [(0, 1), (1, 1), (2, 1), (2, 2)],
        [(1, 0), (1, 1), (0, 2), (1, 2)],
    ],
    // L
    [
        [(2, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (1, 1), (1, 2), (2, 2)],
        [(0, 1), (1, 1), (2, 1), (0, 2)],
        [(0, 0), (1, 0), (1, 1), (1, 2)],
    ],
];

fn tetris_color(kind: usize) -> Color {
    match kind {
        0 => Color::Cyan,
        1 => Color::Yellow,
        2 => Color::Magenta,
        3 => Color::Green,
        4 => Color::Red,
        5 => Color::Blue,
        _ => Color::DarkYellow,
    }
}

fn is_valid_piece(
    board: &[[Option<usize>; TETRIS_W]; TETRIS_H],
    kind: usize,
    rot: usize,
    px: i32,
    py: i32,
) -> bool {
    for &(dx, dy) in &TETROMINOES[kind][rot] {
        let nx = px + dx;
        let ny = py + dy;
        if nx < 0 || nx >= TETRIS_W as i32 || ny < 0 || ny >= TETRIS_H as i32 {
            return false;
        }
        if board[ny as usize][nx as usize].is_some() {
            return false;
        }
    }
    true
}

fn run_tetris(stdout: &mut io::Stdout) -> io::Result<()> {
    let mut rng = rand::rng();
    let mut board: [[Option<usize>; TETRIS_W]; TETRIS_H] = [[None; TETRIS_W]; TETRIS_H];
    let mut kind = rng.random_range(0..7);
    let mut rot = 0usize;
    let mut px: i32 = 3;
    let mut py: i32 = 0;
    let mut score = 0u32;
    let mut lines_cleared = 0u32;
    let mut last_tick = Instant::now();
    let mut needs_redraw = true;

    loop {
        let drop_interval =
            Duration::from_millis(450u64.saturating_sub((lines_cleared as u64) * 20).max(90));

        if event::poll(Duration::from_millis(15))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Left | KeyCode::Char('a') => {
                            if is_valid_piece(&board, kind, rot, px - 1, py) {
                                px -= 1;
                                needs_redraw = true;
                            }
                        }
                        KeyCode::Right | KeyCode::Char('d') => {
                            if is_valid_piece(&board, kind, rot, px + 1, py) {
                                px += 1;
                                needs_redraw = true;
                            }
                        }
                        KeyCode::Up | KeyCode::Char('w') => {
                            let next_rot = (rot + 1) % 4;
                            for kick in [0, -1, 1, -2, 2] {
                                if is_valid_piece(&board, kind, next_rot, px + kick, py) {
                                    rot = next_rot;
                                    px += kick;
                                    needs_redraw = true;
                                    break;
                                }
                            }
                        }
                        KeyCode::Down | KeyCode::Char('s') => {
                            if is_valid_piece(&board, kind, rot, px, py + 1) {
                                py += 1;
                                score += 1;
                                needs_redraw = true;
                            }
                        }
                        KeyCode::Char(' ') => {
                            while is_valid_piece(&board, kind, rot, px, py + 1) {
                                py += 1;
                                score += 2;
                            }
                            last_tick = Instant::now() - drop_interval;
                            needs_redraw = true;
                        }
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= drop_interval {
            last_tick = Instant::now();
            needs_redraw = true;

            if is_valid_piece(&board, kind, rot, px, py + 1) {
                py += 1;
            } else {
                for &(dx, dy) in &TETROMINOES[kind][rot] {
                    let nx = (px + dx) as usize;
                    let ny = (py + dy) as usize;
                    board[ny][nx] = Some(kind);
                }

                let mut cleared = 0u32;
                let mut y = TETRIS_H;
                while y > 0 {
                    y -= 1;
                    if board[y].iter().all(|cell| cell.is_some()) {
                        cleared += 1;
                        for row in (1..=y).rev() {
                            board[row] = board[row - 1];
                        }
                        board[0] = [None; TETRIS_W];
                        y += 1;
                    }
                }

                if cleared > 0 {
                    lines_cleared += cleared;
                    score += match cleared {
                        1 => 100,
                        2 => 300,
                        3 => 500,
                        _ => 800,
                    };
                }

                kind = rng.random_range(0..7);
                rot = 0;
                px = 3;
                py = 0;

                if !is_valid_piece(&board, kind, rot, px, py) {
                    show_game_over(stdout, "TETRIS", score)?;
                    return Ok(());
                }
            }
        }

        if needs_redraw {
            needs_redraw = false;
            let active_cells: [(i32, i32); 4] =
                TETROMINOES[kind][rot].map(|(dx, dy)| (px + dx, py + dy));

            execute!(
                stdout,
                terminal::Clear(ClearType::All),
                cursor::MoveTo(2, 0),
                Print(format!(
                    "TETRIS | Score: {} | Lines: {} | A/D: Move | W: Rotate | S: Soft | Space: Drop | Q: Quit",
                    score, lines_cleared
                ))
            )?;

            for y in 0..TETRIS_H {
                execute!(stdout, cursor::MoveTo(2, y as u16 + 2), Print("<!"))?;
                for x in 0..TETRIS_W {
                    if active_cells.contains(&(x as i32, y as i32)) {
                        execute!(
                            stdout,
                            SetForegroundColor(tetris_color(kind)),
                            Print("[]"),
                            ResetColor
                        )?;
                    } else if let Some(locked_kind) = board[y][x] {
                        execute!(
                            stdout,
                            SetForegroundColor(tetris_color(locked_kind)),
                            Print("[]"),
                            ResetColor
                        )?;
                    } else {
                        execute!(stdout, Print(" ."))?;
                    }
                }
                execute!(stdout, Print("!>"))?;
            }

            execute!(
                stdout,
                cursor::MoveTo(2, TETRIS_H as u16 + 2),
                Print("<!====================!>")
            )?;
            stdout.flush()?;
        }
    }
}

// ==========================================
// 6. GAME FIVE: MINESWEEPER (UPGRADED)
// ==========================================
const MINE_W: usize = 12;
const MINE_H: usize = 10;
const MINE_COUNT: usize = 15;

#[derive(Clone, Copy)]
struct MineCell {
    has_mine: bool,
    revealed: bool,
    flagged: bool,
    adjacent: u8,
}

fn populate_mines(grid: &mut [[MineCell; MINE_W]; MINE_H], safe_x: usize, safe_y: usize) {
    let mut rng = rand::rng();
    let mut placed = 0;

    while placed < MINE_COUNT {
        let rx = rng.random_range(0..MINE_W);
        let ry = rng.random_range(0..MINE_H);
        let in_safe_zone =
            (rx as i32 - safe_x as i32).abs() <= 1 && (ry as i32 - safe_y as i32).abs() <= 1;

        if !grid[ry][rx].has_mine && !in_safe_zone {
            grid[ry][rx].has_mine = true;
            placed += 1;
        }
    }

    for y in 0..MINE_H {
        for x in 0..MINE_W {
            if grid[y][x].has_mine {
                continue;
            }
            let mut count = 0u8;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0
                        && nx < MINE_W as i32
                        && ny >= 0
                        && ny < MINE_H as i32
                        && grid[ny as usize][nx as usize].has_mine
                    {
                        count += 1;
                    }
                }
            }
            grid[y][x].adjacent = count;
        }
    }
}

fn reveal_flood(grid: &mut [[MineCell; MINE_W]; MINE_H], start_x: usize, start_y: usize) {
    let mut queue = VecDeque::from([(start_x, start_y)]);
    while let Some((x, y)) = queue.pop_front() {
        if grid[y][x].revealed || grid[y][x].flagged {
            continue;
        }
        grid[y][x].revealed = true;
        if grid[y][x].adjacent == 0 && !grid[y][x].has_mine {
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && nx < MINE_W as i32 && ny >= 0 && ny < MINE_H as i32 {
                        let (ux, uy) = (nx as usize, ny as usize);
                        if !grid[uy][ux].revealed && !grid[uy][ux].flagged {
                            queue.push_back((ux, uy));
                        }
                    }
                }
            }
        }
    }
}

fn render_minesweeper_board(
    stdout: &mut io::Stdout,
    grid: &[[MineCell; MINE_W]; MINE_H],
    cx: usize,
    cy: usize,
    status_line: &str,
    game_over_reveal: bool,
) -> io::Result<()> {
    execute!(
        stdout,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(2, 0),
        Print(status_line),
        cursor::MoveTo(6, 2),
        SetForegroundColor(Color::DarkGrey),
        Print(" A  B  C  D  E  F  G  H  I  J  K  L "),
        ResetColor,
        cursor::MoveTo(5, 3),
        Print("+------------------------------------+")
    )?;

    for y in 0..MINE_H {
        execute!(
            stdout,
            cursor::MoveTo(2, y as u16 + 4),
            SetForegroundColor(Color::DarkGrey),
            Print(format!("{:>2} ", y + 1)),
            ResetColor,
            Print("|")
        )?;

        for x in 0..MINE_W {
            let is_cursor = !game_over_reveal && x == cx && y == cy;
            let cell = grid[y][x];

            if is_cursor {
                execute!(stdout, SetBackgroundColor(Color::DarkGrey))?;
            }

            if game_over_reveal && cell.has_mine && !cell.flagged {
                execute!(stdout, SetForegroundColor(Color::Red), Print(" * "))?;
            } else if game_over_reveal && cell.flagged && !cell.has_mine {
                execute!(stdout, SetForegroundColor(Color::Yellow), Print(" X "))?;
            } else if cell.flagged {
                execute!(stdout, SetForegroundColor(Color::Red), Print(" F "))?;
            } else if !cell.revealed {
                execute!(stdout, SetForegroundColor(Color::DarkGrey), Print(" . "))?;
            } else if cell.adjacent == 0 {
                execute!(stdout, Print("   "))?;
            } else {
                let num_color = match cell.adjacent {
                    1 => Color::Blue,
                    2 => Color::Green,
                    3 => Color::Red,
                    4 => Color::Magenta,
                    5 => Color::DarkRed,
                    6 => Color::Cyan,
                    _ => Color::Yellow,
                };
                execute!(
                    stdout,
                    SetForegroundColor(num_color),
                    Print(format!(" {} ", cell.adjacent))
                )?;
            }

            execute!(stdout, ResetColor)?;
        }
        execute!(stdout, Print("|"))?;
    }

    execute!(
        stdout,
        cursor::MoveTo(5, MINE_H as u16 + 4),
        Print("+------------------------------------+"),
        cursor::MoveTo(2, MINE_H as u16 + 6),
        Print("Controls: WASD/Arrows Move | Space/Enter Dig or Chord | F Flag | Q Quit")
    )?;
    stdout.flush()
}

fn run_minesweeper(stdout: &mut io::Stdout) -> io::Result<()> {
    let mut grid = [[MineCell {
        has_mine: false,
        revealed: false,
        flagged: false,
        adjacent: 0,
    }; MINE_W]; MINE_H];

    let mut first_dig = true;
    let mut cx: usize = MINE_W / 2;
    let mut cy: usize = MINE_H / 2;
    let start_time = Instant::now();

    loop {
        let flags_used = grid.iter().flatten().filter(|c| c.flagged).count();
        let revealed_safe = grid
            .iter()
            .flatten()
            .filter(|c| c.revealed && !c.has_mine)
            .count();
        let total_safe = MINE_W * MINE_H - MINE_COUNT;
        let elapsed = start_time.elapsed().as_secs();

        if revealed_safe == total_safe {
            let score = 1000u32.saturating_sub((elapsed as u32) * 5);
            show_game_over(stdout, "MINESWEEPER (CLEARED!)", score)?;
            return Ok(());
        }

        let status = format!(
            "MINESWEEPER | Mines Left: {} | Safe Left: {} | Time: {}s",
            MINE_COUNT as isize - flags_used as isize,
            total_safe - revealed_safe,
            elapsed
        );
        render_minesweeper_board(stdout, &grid, cx, cy, &status, false)?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Up | KeyCode::Char('w') => cy = cy.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('s') => {
                    if cy + 1 < MINE_H {
                        cy += 1;
                    }
                }
                KeyCode::Left | KeyCode::Char('a') => cx = cx.saturating_sub(1),
                KeyCode::Right | KeyCode::Char('d') => {
                    if cx + 1 < MINE_W {
                        cx += 1;
                    }
                }
                KeyCode::Char('f') => {
                    if !grid[cy][cx].revealed {
                        grid[cy][cx].flagged = !grid[cy][cx].flagged;
                    }
                }
                KeyCode::Char(' ') | KeyCode::Enter => {
                    if grid[cy][cx].flagged {
                        continue;
                    }

                    if first_dig {
                        populate_mines(&mut grid, cx, cy);
                        first_dig = false;
                    }

                    // Chord if already revealed and adjacent flag count matches
                    if grid[cy][cx].revealed && grid[cy][cx].adjacent > 0 {
                        let mut adj_flags = 0u8;
                        let mut neighbors = Vec::new();
                        for dy in -1i32..=1 {
                            for dx in -1i32..=1 {
                                if dx == 0 && dy == 0 {
                                    continue;
                                }
                                let nx = cx as i32 + dx;
                                let ny = cy as i32 + dy;
                                if nx >= 0 && nx < MINE_W as i32 && ny >= 0 && ny < MINE_H as i32 {
                                    let (ux, uy) = (nx as usize, ny as usize);
                                    if grid[uy][ux].flagged {
                                        adj_flags += 1;
                                    } else if !grid[uy][ux].revealed {
                                        neighbors.push((ux, uy));
                                    }
                                }
                            }
                        }

                        if adj_flags == grid[cy][cx].adjacent {
                            let mut hit_mine = false;
                            for (nx, ny) in neighbors {
                                if grid[ny][nx].has_mine {
                                    hit_mine = true;
                                } else {
                                    reveal_flood(&mut grid, nx, ny);
                                }
                            }
                            if hit_mine {
                                render_minesweeper_board(
                                    stdout,
                                    &grid,
                                    cx,
                                    cy,
                                    "MINESWEEPER | BOOM! Press any key...",
                                    true,
                                )?;
                                wait_for_keypress()?;
                                show_game_over(stdout, "MINESWEEPER (BOOM!)", revealed_safe as u32 * 10)?;
                                return Ok(());
                            }
                        }
                    } else if grid[cy][cx].has_mine {
                        render_minesweeper_board(
                            stdout,
                            &grid,
                            cx,
                            cy,
                            "MINESWEEPER | BOOM! Press any key...",
                            true,
                        )?;
                        wait_for_keypress()?;
                        show_game_over(stdout, "MINESWEEPER (BOOM!)", revealed_safe as u32 * 10)?;
                        return Ok(());
                    } else {
                        reveal_flood(&mut grid, cx, cy);
                    }
                }
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                _ => {}
            }
        }
    }
}

// ==========================================
// 7. GAME SIX: WORDLE (WITH KEYBOARD ELIMINATION)
// ==========================================
const WORD_LIST: &[&str] = &[
    "APPLE", "BRAVE", "CRANE", "DRIVE", "EMBER", "FLAME", "GRAPE", "HOUSE", "INPUT", "JOKER",
    "KNIFE", "LEMON", "MANGO", "NIGHT", "OCEAN", "PIANO", "QUEST", "RIVER", "STONE", "TRAIN",
    "ULTRA", "VIVID", "WHALE", "YOUTH", "ZEBRA", "STACK", "RUSTY", "TRAIT", "MACRO", "SLICE",
    "AUDIO", "BEACH", "CLOUD", "DELTA", "EARTH", "FROST", "GIANT", "HEART", "INDEX", "LOGIC",
    "METAL", "NERVE", "ORBIT", "PRISM", "QUERY", "RADAR", "SOLAR", "TIGER", "UNITY", "VOICE",
    "WORLD", "XENON", "YIELD", "ZONAL", "BLAZE", "CHARM", "DRIFT", "EPOCH", "FLINT", "GLORY",
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum LetterHint {
    Unknown = 0,
    Absent = 1,
    Present = 2,
    Correct = 3,
}

fn evaluate_wordle_guess(secret: &[char; 5], guess: &[char; 5]) -> [LetterHint; 5] {
    let mut hints = [LetterHint::Absent; 5];
    let mut used = [false; 5];

    // Pass 1: Exact position matches
    for i in 0..5 {
        if guess[i] == secret[i] {
            hints[i] = LetterHint::Correct;
            used[i] = true;
        }
    }

    // Pass 2: Misplaced letters
    for i in 0..5 {
        if hints[i] == LetterHint::Correct {
            continue;
        }
        for j in 0..5 {
            if !used[j] && guess[i] == secret[j] {
                hints[i] = LetterHint::Present;
                used[j] = true;
                break;
            }
        }
    }

    hints
}

fn run_wordle(stdout: &mut io::Stdout) -> io::Result<()> {
    let mut rng = rand::rng();
    let secret_str = WORD_LIST[rng.random_range(0..WORD_LIST.len())];
    let secret: [char; 5] = secret_str
        .chars()
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let mut history: Vec<([char; 5], [LetterHint; 5])> = Vec::new();
    let mut key_states: HashMap<char, LetterHint> = HashMap::new();
    let mut current = String::new();
    let mut message = String::from("Type a 5-letter word and press ENTER.");

    let qwerty_rows = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"];

    loop {
        execute!(
            stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(2, 1),
            SetForegroundColor(Color::Cyan),
            Print("=== WORDLE ==="),
            ResetColor,
            cursor::MoveTo(2, 2),
            Print("Type letters | Backspace: Delete | Enter: Submit | Esc: Menu")
        )?;

        // Render 6 guess rows
        for row in 0..6 {
            execute!(stdout, cursor::MoveTo(6, 4 + row as u16 * 2))?;
            if row < history.len() {
                let (letters, hints) = &history[row];
                for i in 0..5 {
                    let bg = match hints[i] {
                        LetterHint::Correct => Color::Green,
                        LetterHint::Present => Color::Yellow,
                        _ => Color::DarkGrey,
                    };
                    execute!(
                        stdout,
                        SetBackgroundColor(bg),
                        SetForegroundColor(Color::Black),
                        Print(format!(" {} ", letters[i])),
                        ResetColor,
                        Print(" ")
                    )?;
                }
            } else if row == history.len() {
                let chars: Vec<char> = current.chars().collect();
                for i in 0..5 {
                    let ch = chars.get(i).copied().unwrap_or('_');
                    execute!(
                        stdout,
                        SetBackgroundColor(Color::DarkBlue),
                        SetForegroundColor(Color::White),
                        Print(format!(" {} ", ch)),
                        ResetColor,
                        Print(" ")
                    )?;
                }
            } else {
                for _ in 0..5 {
                    execute!(stdout, SetForegroundColor(Color::DarkGrey), Print("[ . ]"), ResetColor)?;
                }
            }
        }

        // Render live QWERTY elimination keyboard
        for (r_idx, row_chars) in qwerty_rows.iter().enumerate() {
            let indent = match r_idx {
                0 => 2,
                1 => 4,
                _ => 7,
            };
            execute!(stdout, cursor::MoveTo(indent, 17 + r_idx as u16 * 2))?;
            for ch in row_chars.chars() {
                let state = key_states.get(&ch).copied().unwrap_or(LetterHint::Unknown);
                let (bg, fg) = match state {
                    LetterHint::Correct => (Color::Green, Color::Black),
                    LetterHint::Present => (Color::Yellow, Color::Black),
                    LetterHint::Absent => (Color::Black, Color::DarkGrey),
                    LetterHint::Unknown => (Color::Grey, Color::Black),
                };
                execute!(
                    stdout,
                    SetBackgroundColor(bg),
                    SetForegroundColor(fg),
                    Print(format!(" {} ", ch)),
                    ResetColor,
                    Print(" ")
                )?;
            }
        }

        execute!(stdout, cursor::MoveTo(2, 23), Print(&message))?;
        stdout.flush()?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char(c) if c.is_ascii_alphabetic() && current.len() < 5 => {
                    current.push(c.to_ascii_uppercase());
                }
                KeyCode::Backspace => {
                    current.pop();
                }
                KeyCode::Enter => {
                    if current.len() < 5 {
                        message = String::from("Word must be 5 letters!");
                        continue;
                    }
                    let guess_arr: [char; 5] = current
                        .chars()
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap();
                    let hints = evaluate_wordle_guess(&secret, &guess_arr);

                    // Update keyboard state (never downgrade Correct -> Present -> Absent)
                    for i in 0..5 {
                        let ch = guess_arr[i];
                        let prev = key_states.get(&ch).copied().unwrap_or(LetterHint::Unknown);
                        if hints[i] > prev {
                            key_states.insert(ch, hints[i]);
                        }
                    }

                    history.push((guess_arr, hints));
                    current.clear();

                    if hints.iter().all(|&h| h == LetterHint::Correct) {
                        let score = (7 - history.len() as u32) * 100;
                        show_game_over(stdout, "WORDLE (SOLVED!)", score)?;
                        return Ok(());
                    } else if history.len() == 6 {
                        let title = format!("WORDLE (WORD WAS {})", secret_str);
                        show_game_over(stdout, &title, 0)?;
                        return Ok(());
                    } else {
                        message = format!("{} tries remaining.", 6 - history.len());
                    }
                }
                KeyCode::Esc => return Ok(()),
                _ => {}
            }
        }
    }
}

fn wait_for_keypress() -> io::Result<()> {
    loop {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                break;
            }
        }
    }
    Ok(())
}

fn show_game_over(stdout: &mut io::Stdout, title: &str, score: u32) -> io::Result<()> {
    execute!(
        stdout,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(4, 4),
        SetForegroundColor(Color::Red),
        Print(format!("GAME OVER - {}", title)),
        ResetColor,
        cursor::MoveTo(4, 6),
        Print(format!("Final Score: {}", score)),
        cursor::MoveTo(4, 8),
        Print("Press any key to return to the menu...")
    )?;
    stdout.flush()?;

    wait_for_keypress()
}

