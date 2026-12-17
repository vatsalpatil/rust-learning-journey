//! # ui.rs: drawing the game in the terminal
//!
//! Terminals understand "ANSI escape codes": special text that starts with
//! the ESC character (`\x1b`) and changes colours or moves the cursor instead
//! of being printed. For example `\x1b[48;2;240;217;181m` means
//! "from now on, the background colour is RGB(240, 217, 181)".
//!
//! This file builds the board and a side panel as lists of lines
//! (`Vec<String>`), then prints them next to each other.
//!
//! New ideas in this file:
//! - `const` strings and `format!` to build coloured text.
//! - `&[T]` slices as parameters (works with any Vec or array).
//! - `.chunks(2)`, `.rev()`, `.iter().filter(...)`: list helpers.
//! - Returning a `String` from a function vs borrowing `&str`.

use crate::board::{square_name, Board, Square};
use crate::moves::Move;
use crate::piece::{Color, Kind};

// --- Colour codes --------------------------------------------------------
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RUST: &str = "\x1b[38;2;247;76;0m"; // Rust-logo orange
const GOLD: &str = "\x1b[38;2;255;196;0m";
const RED: &str = "\x1b[38;2;255;90;90m";
const GREEN: &str = "\x1b[38;2;120;220;120m";
const GREY: &str = "\x1b[38;2;150;150;160m";

/// Background colour code from an RGB triple.
fn bg((r, g, b): (u8, u8, u8)) -> String {
    format!("\x1b[48;2;{};{};{}m", r, g, b)
}
/// Text (foreground) colour code from an RGB triple.
fn fg((r, g, b): (u8, u8, u8)) -> String {
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

// Square colours: a steel-blue and sky-blue board.
// Many terminals (VS Code, the Claude app's terminal panel) have a "minimum
// contrast ratio" setting: if text is too close in brightness to its
// background, the terminal secretly recolours it. So every square here has
// the SAME medium brightness (contrast above 4.5 with both pure white and pure
// black), and light/dark squares differ by SHADE instead: steel vs sky.
// That way White's pieces stay white and Black's stay black in every terminal.
const LIGHT: (u8, u8, u8) = (98, 120, 139); // steel blue
const DARK: (u8, u8, u8) = (60, 121, 181); // sky blue
const LAST_LIGHT: (u8, u8, u8) = (140, 114, 38); // last move, gold
const LAST_DARK: (u8, u8, u8) = (149, 111, 30);
const CHECK: (u8, u8, u8) = (218, 57, 47); // king in check
const HINT_LIGHT: (u8, u8, u8) = (79, 128, 79); // "you can move here"
const HINT_DARK: (u8, u8, u8) = (66, 132, 74);

/// Clear the screen and move the cursor to the top-left corner.
pub fn clear_screen() {
    print!("\x1b[2J\x1b[H");
}

/// Draw everything: title, board, side panel, and the message line.
pub fn draw(board: &Board, last: Option<Move>, hints: &[Square], log: &[String], message: &str) {
    clear_screen();
    let board_lines = board_lines(board, last, hints);
    let panel = panel_lines(board, log);

    println!();
    println!("   {}{}♜  R U S T   C H E S S  ♜{}", BOLD, RUST, RESET);
    println!();

    // Print the board and the panel side by side. The board has 10 lines,
    // the panel may have more or fewer: `max` covers the longer one.
    let height = board_lines.len().max(panel.len());
    for i in 0..height {
        // `.get(i)` returns Option<&String>: None past the end, so no crash.
        let left = board_lines.get(i).map(|s| s.as_str()).unwrap_or(BLANK_BOARD_LINE);
        let right = panel.get(i).map(|s| s.as_str()).unwrap_or("");
        println!("{}     {}", left, right);
    }

    println!();
    if !message.is_empty() {
        println!("  {}", message);
    }
}

/// The board is 3 + 8*3 + 3 = 30 characters wide; this keeps the panel aligned.
const BLANK_BOARD_LINE: &str = "                              ";

/// The 8x8 board plus file letters (a..h) above and below and rank numbers (8..1)
/// on both sides. White is at the bottom, like on a real board.
fn board_lines(board: &Board, last: Option<Move>, hints: &[Square]) -> Vec<String> {
    let mut lines = Vec::new();
    let files = format!("{}    a  b  c  d  e  f  g  h    {}", GREY, RESET);
    lines.push(files.clone());

    // Rows 7 down to 0, so rank 8 is printed first (at the top).
    for row in (0..8).rev() {
        let mut line = format!("{} {} {}", GREY, row + 1, RESET);
        for col in 0..8 {
            let sq = (row, col);
            let is_light = (row + col) % 2 == 1; // a1 (0,0) is a dark square
            let in_check_king = matches!(board.get(sq),
                Some(p) if p.kind == Kind::King && p.color == board.turn && board.in_check(p.color));
            let was_last_move = matches!(last, Some(m) if m.from == sq || m.to == sq);

            // Pick the background: check > hint > last move > normal.
            // An `if` chain that gives back a value, like Part 4's minimum balance rule.
            let colour = if in_check_king {
                CHECK
            } else if hints.contains(&sq) {
                if is_light { HINT_LIGHT } else { HINT_DARK }
            } else if was_last_move {
                if is_light { LAST_LIGHT } else { LAST_DARK }
            } else if is_light {
                LIGHT
            } else {
                DARK
            };

            // What to print inside the square: a piece, a hint dot, or a space.
            let cell = match board.get(sq) {
                Some(p) => {
                    let ink = if p.color == Color::White { (255, 255, 255) } else { (0, 0, 0) };
                    format!("{}{}{}", BOLD, fg(ink), p.symbol())
                }
                None if hints.contains(&sq) => format!("{}•", fg((0, 0, 0))),
                None => " ".to_string(),
            };
            line.push_str(&format!("{} {} {}", bg(colour), cell, RESET));
        }
        line.push_str(&format!("{} {} {}", GREY, row + 1, RESET));
        lines.push(line);
    }
    lines.push(files);
    lines
}

/// The panel on the right: whose turn, captures, score, move list and help.
fn panel_lines(board: &Board, log: &[String]) -> Vec<String> {
    let mut p = Vec::new();

    // Turn indicator.
    let (dot, name) = match board.turn {
        Color::White => ("○", "White"),
        Color::Black => ("●", "Black"),
    };
    let check = if board.in_check(board.turn) {
        format!("  {}{}CHECK!{}", BOLD, RED, RESET)
    } else {
        String::new()
    };
    p.push(format!("{}Turn{}  {} {}{}{}{}", GREY, RESET, dot, BOLD, name, RESET, check));
    p.push(String::new());

    // Captured pieces: what each side has TAKEN (so the opposite colour).
    p.push(format!("{}Taken by White{}  {}", GREY, RESET, captured_by(board, Color::White)));
    p.push(format!("{}Taken by Black{}  {}", GREY, RESET, captured_by(board, Color::Black)));

    // Material score.
    let score = board.material();
    let score_text = match score {
        0 => format!("{}even{}", GREY, RESET),
        s if s > 0 => format!("{}White +{}{}", GREEN, s, RESET),
        s => format!("{}Black +{}{}", GREEN, -s, RESET),
    };
    p.push(format!("{}Material{}        {}", GREY, RESET, score_text));
    p.push(String::new());

    // Move list: the last 4 full moves, numbered "1. e2-e4   e7-e5".
    p.push(format!("{}{}Moves{}", BOLD, GOLD, RESET));
    // `.chunks(2)` splits the list into pairs: [white move, black move].
    let pairs: Vec<&[String]> = log.chunks(2).collect();
    let start = pairs.len().saturating_sub(4); // saturating_sub: never below 0
    if pairs.is_empty() {
        p.push(format!("{}  (none yet){}", DIM, RESET));
    }
    for (i, pair) in pairs.iter().enumerate().skip(start) {
        let white = &pair[0];
        let black = pair.get(1).map(|s| s.as_str()).unwrap_or("");
        p.push(format!("  {}{:>2}.{} {:<12} {}", GREY, i + 1, RESET, white, black));
    }
    p.push(String::new());

    // How to play: each command next to what it does.
    // `{:<10}` pads the command to 10 characters so the explanations line up.
    p.push(format!("{}{}How to play{}", BOLD, GOLD, RESET));
    let commands = [
        ("e2 e4", "move the piece on e2 to e4"),
        ("moves e2", "show where the piece on e2 can go"),
        ("undo", "take back the last move"),
        ("help", "castling, promotion, more"),
        ("quit", "end the game"),
    ];
    for (cmd, what) in commands {
        p.push(format!("  {}{:<10}{}{}{}{}", GOLD, cmd, RESET, GREY, what, RESET));
    }
    p
}

/// The symbols of all pieces `taker` has captured, e.g. "♟♟♞".
fn captured_by(board: &Board, taker: Color) -> String {
    let victim = taker.opposite();
    let ink = if victim == Color::White { (235, 235, 235) } else { (120, 120, 130) };
    let symbols: String = board
        .captured
        .iter()
        .filter(|p| p.color == victim) // keep only the other side's pieces
        .map(|p| p.symbol()) // turn each piece into its char
        .collect(); // glue the chars into one String
    if symbols.is_empty() {
        format!("{}-{}", DIM, RESET)
    } else {
        format!("{}{}{}", fg(ink), symbols, RESET)
    }
}

/// One line for the move list, e.g. "♞g1-f3", "♟e5xd6", "O-O", "♛h5xf7#".
pub fn describe_move(
    piece_symbol: char,
    mv: Move,
    captured: bool,
    castled: bool,
    check: bool,
    mate: bool,
) -> String {
    let mut text = if castled {
        // King went to column 6 (g) = king side, column 2 (c) = queen side.
        if mv.to.1 == 6 { "O-O".to_string() } else { "O-O-O".to_string() }
    } else {
        let sep = if captured { "x" } else { "-" };
        format!("{}{}{}{}", piece_symbol, square_name(mv.from), sep, square_name(mv.to))
    };
    if let Some(kind) = mv.promotion {
        text.push('=');
        text.push(match kind {
            Kind::Queen => 'Q',
            Kind::Rook => 'R',
            Kind::Bishop => 'B',
            _ => 'N',
        });
    }
    if mate {
        text.push('#');
    } else if check {
        text.push('+');
    }
    text
}

/// The help screen.
pub fn help_text() -> String {
    format!(
        "{b}How to play{r}\n\
         \x20 • Move with two squares: {g}e2 e4{r} (or {g}e2e4{r}, {g}e2-e4{r})\n\
         \x20 • Castle by moving the king two squares: {g}e1 g1{r}\n\
         \x20 • Promote: a pawn becomes a queen, or add a letter: {g}e7 e8 n{r} (q/r/b/n)\n\
         \x20 • {g}moves e2{r}  shows where the piece on e2 can go\n\
         \x20 • {g}undo{r}      takes back the last move\n\
         \x20 • {g}quit{r}      ends the game",
        b = BOLD,
        g = GOLD,
        r = RESET
    )
}

/// Wrap text in red / green for error and success messages.
pub fn error(text: &str) -> String {
    format!("{}✗ {}{}", RED, text, RESET)
}
pub fn info(text: &str) -> String {
    format!("{}✓ {}{}", GREEN, text, RESET)
}
pub fn big(text: &str) -> String {
    format!("{}{}★ {} ★{}", BOLD, GOLD, text, RESET)
}
