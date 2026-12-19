# Rust CLI Games Library

A lightweight, cross-platform terminal arcade built in Rust using crossterm and rand. It bundles six classic games behind an interactive keyboard-driven launcher menu with zero external assets required.

## Included Games

• Snake: Classic grid movement with growing tail mechanics and random food spawning.
• Dodger: Real-time reflex game where you dodge falling obstacles as your score climbs.
• Guess the Number: Number-guessing challenge with high/low feedback and attempt-based scoring.
• Tetris: Full 7-tetromino implementation (I, O, T, S, Z, J, L) with wall-kick rotation, soft/hard drop, and line clearing.
• Minesweeper: 12×10 grid with first-click safety, flood-fill clearing, chording, flag placement, and full board reveal on loss.
• Wordle: 6-attempt 5-letter word puzzle featuring color-coded letter hints and a live QWERTY keyboard elimination display.

Prerequisites

• Rust & Cargo (edition 2021 or newer)
• A terminal with ANSI color support (macOS Terminal, iTerm2, Windows Terminal, or any standard Linux terminal)

Quick Start

1. Clone the repository:bash
git clone https://github.com/lirantul123/rust-cli-games
cd cli-games
Use code with caution.
3. Run the library:bash
cargo run --release
Use code with caution.

Controls


Main Menu


Key	Action
Up / Down or W / S
	Navigate games
Enter
	Launch selected game
Q or Esc
	Quit application


In-Game Controls


Game	Keys	Action
Snake
	WASD / Arrows	Change direction
Dodger
	A / D or Left / Right	Move horizontally
Guess the Number
	0–9, Backspace, Enter	Enter and submit guess
Tetris
	A/D (Left/Right), W (Up), S (Down), Space	Move, rotate, soft drop, hard drop
Minesweeper
	WASD / Arrows, Space / Enter, F	Move cursor, dig/chord, toggle flag
Wordle
	A–Z, Backspace, Enter	Type letters, delete, submit word

(Press Q or Esc inside any game to return to the main menu.)

Dependencies

• crossterm (0.29) — Raw mode handling, alternate screen buffer, cursor control, and non-blocking event polling.
• rand (0.10) — Random piece generation, mine placement, and word selection.

License

MIT
