//! # Part 5: Rust Chess ♜
//!
//! A complete two-player chess game in the terminal, with every official
//! move rule: check, checkmate, stalemate, castling, en passant and promotion.
//!
//! This is the first project split into SEVERAL FILES (modules):
//!
//! | File          | Job                                                    |
//! |---------------|--------------------------------------------------------|
//! | `piece.rs`    | What a piece is: `Color`, `Kind`, `Piece`              |
//! | `board.rs`    | The game state: `Board`, squares, "is this attacked?"  |
//! | `moves.rs`    | The rules: which moves are legal, and playing one      |
//! | `ui.rs`       | Drawing the coloured board and side panel              |
//! | this file     | The game loop: read a command, act on it, repeat       |
//!
//! New ideas in this part (see Chess_Game_README.md for the deep dive):
//! - `mod` + `pub` + `use crate::...`: splitting a program into modules.
//! - `struct` + `impl` + methods (`&self`, `&mut self`).
//! - `enum`s, including enums that CARRY DATA (`Command::Move(from, to, promo)`).
//! - `Option<T>` everywhere: empty squares, "no en passant", "no promotion".
//! - `#[derive(Clone, Copy, PartialEq, Debug)]`.
//! - Closures with `.retain`, `.filter`, `.map`, `.find`, `.collect`.
//! - ANSI escape codes for a colourful terminal UI.

// Declaring the modules. Rust looks for `piece.rs` (etc.) NEXT TO this file.
mod board;
mod moves;
mod piece;
mod ui;

use std::io::{self, Write};

use board::{parse_square, square_name, Board, Square};
use moves::{apply_move, legal_moves, Move};
use piece::Kind;

/// Everything the player can type, turned into data.
/// This `enum` CARRIES values: `Move` holds two squares and maybe a promotion,
/// `Invalid` holds the error text. Python would need a class per option
/// (or a tuple + string tag); Rust makes it one type that `match` can check.
enum Command {
    Move(Square, Square, Option<Kind>),
    ShowMoves(Square),
    Undo,
    Help,
    Quit,
    Invalid(String),
}

fn main() {
    // --- The game's memory ------------------------------------------------
    let mut board = Board::new();
    // Every earlier board + the move that led to it, so `undo` can go back.
    // A Vec of TUPLES: (Board, Option<Move>).
    let mut history: Vec<(Board, Option<Move>)> = Vec::new();
    let mut log: Vec<String> = Vec::new(); // "♞g1-f3", "♟e7-e5", ...
    let mut last_move: Option<Move> = None; // highlighted on the board
    let mut hints: Vec<Square> = Vec::new(); // green squares after "moves e2"
    let mut message = ui::info("White moves first. Type a move like  e2 e4  (or  help).");

    // --- The game loop ------------------------------------------------------
    loop {
        let legal = legal_moves(&board);

        // No legal moves = the game is over. In check -> checkmate, otherwise stalemate.
        if legal.is_empty() {
            let result = if board.in_check(board.turn) {
                format!("CHECKMATE! {} wins", board.turn.opposite().name())
            } else {
                "STALEMATE! It's a draw".to_string()
            };
            ui::draw(&board, last_move, &[], &log, &ui::big(&result));
            println!();
            break;
        }

        ui::draw(&board, last_move, &hints, &log, &message);
        hints.clear();
        message.clear();

        // Prompt. `print!` doesn't end the line, so we `flush` to show it now.
        print!("\n  {} ▸ ", board.turn.name());
        io::stdout().flush().expect("could not write to the terminal");

        // `read_line` returns None when input ends (Ctrl+Z / closed pipe).
        let Some(input) = read_line() else {
            println!();
            break;
        };

        // `match` on our own enum: every option must be handled.
        match parse_command(&input) {
            Command::Quit => {
                println!("\n  {}\n", ui::info("Thanks for playing!"));
                break;
            }

            Command::Help => message = ui::help_text(),

            Command::Undo => match history.pop() {
                // Destructure the tuple straight into our variables.
                Some((old_board, old_last)) => {
                    board = old_board;
                    last_move = old_last;
                    log.pop();
                    message = ui::info("Move taken back.");
                }
                None => message = ui::error("Nothing to undo yet."),
            },

            Command::ShowMoves(from) => {
                // filter: keep moves that start on `from`; map: keep only the target.
                hints = legal.iter().filter(|m| m.from == from).map(|m| m.to).collect();
                hints.dedup(); // a promoting pawn has 4 moves to the same square
                message = if hints.is_empty() {
                    ui::error(&format!("No legal moves from {}.", square_name(from)))
                } else {
                    ui::info(&format!("{} can go to the green squares.", square_name(from)))
                };
            }

            Command::Move(from, to, promotion) => {
                // A pawn reaching the end becomes a queen unless the player chose.
                let wanted = promotion.unwrap_or(Kind::Queen);
                // `.find` returns the first match as Option<&Move>.
                let found = legal.iter().find(|m| {
                    m.from == from
                        && m.to == to
                        && (m.promotion.is_none() || m.promotion == Some(wanted))
                });

                match found {
                    Some(&mv) => {
                        message = play(&mut board, mv, &mut history, &mut log, last_move);
                        last_move = Some(mv);
                    }
                    None => message = ui::error(&why_illegal(&board, from, to)),
                }
            }

            Command::Invalid(text) => message = ui::error(&text),
        }
    }
}

/// Play a legal move and record it. Returns the message to show.
/// Note the `&mut` parameters: this function changes the board, the history
/// and the log that `main` owns, without taking them away from `main`.
fn play(
    board: &mut Board,
    mv: Move,
    history: &mut Vec<(Board, Option<Move>)>,
    log: &mut Vec<String>,
    previous: Option<Move>,
) -> String {
    // Save a full copy BEFORE changing anything, for `undo`.
    history.push((board.clone(), previous));

    let piece = board.get(mv.from).expect("legal moves start on a piece");
    let castled = piece.kind == Kind::King && mv.from.1.abs_diff(mv.to.1) == 2;
    let captured = apply_move(board, mv);

    // After the move it's the OTHER side's turn: are they in check? mated?
    let check = board.in_check(board.turn);
    let mate = check && legal_moves(board).is_empty();
    log.push(ui::describe_move(piece.symbol(), mv, captured.is_some(), castled, check, mate));

    if check && !mate {
        ui::error(&format!("Check! {} must protect the king.", board.turn.name()))
    } else if let Some(p) = captured {
        ui::info(&format!("{} took a {:?}.", board.turn.opposite().name(), p.kind))
    } else if castled {
        ui::info("Castled! The king is tucked away safely.")
    } else {
        String::new()
    }
}

/// Turn what the player typed into a `Command`.
fn parse_command(input: &str) -> Command {
    let text = input.trim().to_lowercase();

    match text.as_str() {
        "quit" | "exit" | "q" => return Command::Quit,
        "help" | "h" | "?" => return Command::Help,
        "undo" | "u" => return Command::Undo,
        "" => return Command::Invalid("Type a move like  e2 e4  or  help.".to_string()),
        _ => {}
    }

    // "moves e2"
    if let Some(rest) = text.strip_prefix("moves") {
        return match parse_square(rest.trim()) {
            Some(sq) => Command::ShowMoves(sq),
            None => Command::Invalid("Try  moves e2  (a square after 'moves').".to_string()),
        };
    }

    // A move: "e2 e4", "e2-e4", "e2e4", "e7 e8 n". Remove spaces and dashes first.
    let compact: String = text.chars().filter(|c| *c != ' ' && *c != '-').collect();
    if compact.len() != 4 && compact.len() != 5 {
        return Command::Invalid(format!("I don't understand \"{}\". Type  help  for examples.", input.trim()));
    }

    // `.get(0..2)` slices the text safely (None instead of a crash).
    let from = compact.get(0..2).and_then(parse_square);
    let to = compact.get(2..4).and_then(parse_square);
    let promotion = match compact.get(4..5) {
        None => None,
        Some("q") => Some(Kind::Queen),
        Some("r") => Some(Kind::Rook),
        Some("b") => Some(Kind::Bishop),
        Some("n") => Some(Kind::Knight),
        Some(_) => return Command::Invalid("Promotion letter must be q, r, b or n.".to_string()),
    };

    // Match on a TUPLE of two Options: both must be Some.
    match (from, to) {
        (Some(f), Some(t)) => Command::Move(f, t, promotion),
        _ => Command::Invalid("Squares go from a1 to h8, like  e2 e4.".to_string()),
    }
}

/// A friendly explanation of why a move was refused.
fn why_illegal(board: &Board, from: Square, to: Square) -> String {
    match board.get(from) {
        None => format!("There is no piece on {}.", square_name(from)),
        Some(p) if p.color != board.turn => {
            format!("That's {}'s piece. It's {}'s turn.", p.color.name(), board.turn.name())
        }
        Some(p) => {
            let mut text = format!(
                "Your {:?} on {} can't go to {}.",
                p.kind,
                square_name(from),
                square_name(to)
            );
            if board.in_check(board.turn) {
                text.push_str(" (Your king is in check!)");
            }
            text.push_str(&format!("  Try  moves {}", square_name(from)));
            text
        }
    }
}

/// Read one line from the keyboard. `None` when there is no more input.
fn read_line() -> Option<String> {
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) => None, // 0 bytes read = end of input
        Ok(_) => Some(line),
        Err(_) => None,
    }
}
