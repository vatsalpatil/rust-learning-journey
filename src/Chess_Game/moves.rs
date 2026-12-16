//! # moves.rs: the rules of chess
//!
//! Finding legal moves happens in two steps:
//! 1. `pseudo_moves`: every move that follows how the pieces move
//!    (a bishop slides diagonally, a pawn steps forward, ...),
//!    ignoring whether it leaves our own king in check.
//! 2. `legal_moves`: for each of those, play it on a COPY of the board and
//!    throw it away if our king is attacked afterwards.
//!
//! Step 2 is simple and always correct: it handles pins, checks, and
//! "you can't move into check" without any special code.
//!
//! New ideas in this file:
//! - `Vec<Move>`: building a list of results with `.push()`.
//! - `&mut Vec<Move>`: lending a list to a helper so it can add to it.
//! - `.clone()`: a full independent copy of the board.
//! - `.retain(...)` / `.iter().any(...)`: list methods that take closures.

use crate::board::{
    on_board, Board, Square, BISHOP_DIRS, KING_STEPS, KNIGHT_JUMPS, ROOK_DIRS,
};
use crate::piece::{Color, Kind, Piece};

/// One move: from a square to a square, plus what a pawn turns into when
/// it reaches the last row (`None` for every other move).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promotion: Option<Kind>,
}

/// All legal moves for the side whose turn it is.
pub fn legal_moves(board: &Board) -> Vec<Move> {
    let me = board.turn;
    let mut moves = pseudo_moves(board);

    // Keep only the moves after which my king is NOT attacked.
    // `retain` walks the list and keeps an item when the closure returns true.
    moves.retain(|mv| {
        let mut copy = board.clone(); // try it on a copy, never on the real board
        apply_move(&mut copy, *mv);
        !copy.in_check(me)
    });
    moves
}

/// All moves that follow piece movement rules (may still leave the king in check).
fn pseudo_moves(board: &Board) -> Vec<Move> {
    let mut moves = Vec::new();
    for row in 0..8 {
        for col in 0..8 {
            // `let ... else`: unpack the square, or skip to the next one.
            let Some(piece) = board.squares[row][col] else {
                continue;
            };
            if piece.color != board.turn {
                continue;
            }
            let from = (row, col);
            // One `match` decides which helper fills the list.
            match piece.kind {
                Kind::Pawn => pawn_moves(board, from, &mut moves),
                Kind::Knight => step_moves(board, from, &KNIGHT_JUMPS, &mut moves),
                Kind::King => {
                    step_moves(board, from, &KING_STEPS, &mut moves);
                    castling_moves(board, from, &mut moves);
                }
                Kind::Bishop => slide_moves(board, from, &BISHOP_DIRS, &mut moves),
                Kind::Rook => slide_moves(board, from, &ROOK_DIRS, &mut moves),
                Kind::Queen => {
                    // A queen = a rook + a bishop.
                    slide_moves(board, from, &ROOK_DIRS, &mut moves);
                    slide_moves(board, from, &BISHOP_DIRS, &mut moves);
                }
            }
        }
    }
    moves
}

/// Can a piece of colour `me` land on (r, c)? Yes if it's on the board and
/// either empty or holding an enemy (a capture).
fn can_land(board: &Board, r: i32, c: i32, me: Color) -> bool {
    if !on_board(r, c) {
        return false;
    }
    match board.squares[r as usize][c as usize] {
        None => true,
        Some(p) => p.color != me,
    }
}

/// Knights and kings: try each fixed jump once.
/// `steps: &[(i32, i32)]` is a SLICE: a borrowed view of any array, any length.
fn step_moves(board: &Board, from: Square, steps: &[(i32, i32)], moves: &mut Vec<Move>) {
    let me = board.turn;
    for (dr, dc) in steps {
        let (r, c) = (from.0 as i32 + dr, from.1 as i32 + dc);
        if can_land(board, r, c, me) {
            moves.push(Move { from, to: (r as usize, c as usize), promotion: None });
        }
    }
}

/// Bishops, rooks, queens: keep sliding until something is in the way.
fn slide_moves(board: &Board, from: Square, dirs: &[(i32, i32)], moves: &mut Vec<Move>) {
    let me = board.turn;
    for (dr, dc) in dirs {
        let (mut r, mut c) = (from.0 as i32 + dr, from.1 as i32 + dc);
        while on_board(r, c) {
            let to = (r as usize, c as usize);
            match board.get(to) {
                None => {
                    moves.push(Move { from, to, promotion: None });
                }
                Some(p) => {
                    if p.color != me {
                        moves.push(Move { from, to, promotion: None }); // capture
                    }
                    break; // blocked: can't jump over pieces
                }
            }
            r += dr;
            c += dc;
        }
    }
}

/// Pawns have the most special rules of any piece.
fn pawn_moves(board: &Board, from: Square, moves: &mut Vec<Move>) {
    let me = board.turn;
    // White moves up the rows (+1), Black moves down (-1).
    let (dir, start_row, last_row) = match me {
        Color::White => (1, 1, 7),
        Color::Black => (-1, 6, 0),
    };
    let row = from.0 as i32;
    let col = from.1 as i32;
    let one = row + dir;

    // Helper: add a pawn move, turning it into 4 moves when it promotes.
    let mut add = |to: Square| {
        if to.0 == last_row {
            for kind in [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight] {
                moves.push(Move { from, to, promotion: Some(kind) });
            }
        } else {
            moves.push(Move { from, to, promotion: None });
        }
    };

    // 1. One step forward, only onto an EMPTY square (pawns never capture forward).
    if on_board(one, col) && board.get((one as usize, from.1)).is_none() {
        add((one as usize, from.1));

        // 2. Two steps from the starting row, if both squares are empty.
        let two = row + 2 * dir;
        if from.0 == start_row && board.get((two as usize, from.1)).is_none() {
            add((two as usize, from.1));
        }
    }

    // 3. Diagonal captures (and en passant).
    for dc in [-1, 1] {
        let c = col + dc;
        if !on_board(one, c) {
            continue;
        }
        let to = (one as usize, c as usize);
        let enemy_there = matches!(board.get(to), Some(p) if p.color != me);
        if enemy_there || board.en_passant == Some(to) {
            add(to);
        }
    }
}

/// Castling: the king jumps two squares toward a rook, and the rook hops
/// over it. Allowed only if:
/// - neither piece has moved (the rights are still `true`),
/// - the squares between them are empty,
/// - the king is not in check, and does not pass through or land on an attacked square.
fn castling_moves(board: &Board, from: Square, moves: &mut Vec<Move>) {
    let me = board.turn;
    let enemy = me.opposite();
    let row = if me == Color::White { 0 } else { 7 };
    if from != (row, 4) || board.is_attacked(from, enemy) {
        return;
    }
    let (king_side, queen_side) = match me {
        Color::White => (board.castling.white_king_side, board.castling.white_queen_side),
        Color::Black => (board.castling.black_king_side, board.castling.black_queen_side),
    };
    let empty = |c: usize| board.get((row, c)).is_none();
    let safe = |c: usize| !board.is_attacked((row, c), enemy);

    // King side (O-O): f and g empty and safe.
    if king_side && empty(5) && empty(6) && safe(5) && safe(6) {
        moves.push(Move { from, to: (row, 6), promotion: None });
    }
    // Queen side (O-O-O): b, c, d empty; the king only crosses d and c.
    if queen_side && empty(1) && empty(2) && empty(3) && safe(3) && safe(2) {
        moves.push(Move { from, to: (row, 2), promotion: None });
    }
}

/// Play a move on the board (it must be one from `legal_moves` or `pseudo_moves`).
/// Returns the captured piece, if any, so the caller can show "x" in the log.
pub fn apply_move(board: &mut Board, mv: Move) -> Option<Piece> {
    // `.expect` is fine here: a move always starts on a piece.
    let piece = board.get(mv.from).expect("a move must start on a piece");
    let mut captured = board.get(mv.to);

    // --- En passant: the captured pawn is BESIDE us, not on the target square.
    if piece.kind == Kind::Pawn && board.en_passant == Some(mv.to) && captured.is_none() {
        let victim = (mv.from.0, mv.to.1); // same row we started on, target column
        captured = board.get(victim);
        board.set(victim, None);
    }

    // --- Castling: the king moves 2 columns, so also move the rook.
    if piece.kind == Kind::King && (mv.to.1 as i32 - mv.from.1 as i32).abs() == 2 {
        let row = mv.from.0;
        let (rook_from, rook_to) = if mv.to.1 == 6 { (7, 5) } else { (0, 3) };
        let rook = board.get((row, rook_from));
        board.set((row, rook_from), None);
        board.set((row, rook_to), rook);
    }

    // --- The move itself (plus promotion).
    board.set(mv.from, None);
    let landed = match mv.promotion {
        Some(kind) => Piece::new(kind, piece.color),
        None => piece,
    };
    board.set(mv.to, Some(landed));

    // --- New en passant square: only right after a two-step pawn move.
    board.en_passant = None;
    if piece.kind == Kind::Pawn && (mv.to.0 as i32 - mv.from.0 as i32).abs() == 2 {
        let middle_row = (mv.from.0 + mv.to.0) / 2;
        board.en_passant = Some((middle_row, mv.from.1));
    }

    // --- Castling rights: lost when the king or a rook moves, or a rook is captured.
    // Checking both `from` and `to` covers "my rook moved" AND "my rook was taken".
    for sq in [mv.from, mv.to] {
        match sq {
            (0, 4) => {
                board.castling.white_king_side = false;
                board.castling.white_queen_side = false;
            }
            (7, 4) => {
                board.castling.black_king_side = false;
                board.castling.black_queen_side = false;
            }
            (0, 0) => board.castling.white_queen_side = false,
            (0, 7) => board.castling.white_king_side = false,
            (7, 0) => board.castling.black_queen_side = false,
            (7, 7) => board.castling.black_king_side = false,
            _ => {}
        }
    }

    if let Some(p) = captured {
        board.captured.push(p);
    }
    board.turn = board.turn.opposite();
    captured
}

// ---------------------------------------------------------------------------
// Tests: run with `cargo test --bin chess_game`
//
// "Perft" (performance test) counts every possible game up to N moves deep.
// Chess programmers publish the exact counts for tricky positions, so if our
// numbers match, our rules (castling, en passant, promotion, pins, checks)
// are right. `#[cfg(test)]` means this code is only compiled for `cargo test`.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*; // everything from moves.rs

    /// Count all move sequences of length `depth`.
    fn perft(board: &Board, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut total = 0;
        for mv in legal_moves(board) {
            let mut next = board.clone();
            apply_move(&mut next, mv);
            total += perft(&next, depth - 1);
        }
        total
    }

    /// Build a board from the piece-placement and side-to-move part of a FEN string
    /// (the standard text format for chess positions), plus castling rights.
    fn from_fen(fen: &str) -> Board {
        let mut board = Board::new();
        board.squares = [[None; 8]; 8];
        let parts: Vec<&str> = fen.split(' ').collect();
        for (i, rank_text) in parts[0].split('/').enumerate() {
            let row = 7 - i;
            let mut col = 0;
            for ch in rank_text.chars() {
                if let Some(skip) = ch.to_digit(10) {
                    col += skip as usize;
                    continue;
                }
                let color = if ch.is_uppercase() { Color::White } else { Color::Black };
                let kind = match ch.to_ascii_lowercase() {
                    'p' => Kind::Pawn,
                    'n' => Kind::Knight,
                    'b' => Kind::Bishop,
                    'r' => Kind::Rook,
                    'q' => Kind::Queen,
                    _ => Kind::King,
                };
                board.squares[row][col] = Some(Piece::new(kind, color));
                col += 1;
            }
        }
        board.turn = if parts[1] == "w" { Color::White } else { Color::Black };
        let c = parts[2];
        board.castling.white_king_side = c.contains('K');
        board.castling.white_queen_side = c.contains('Q');
        board.castling.black_king_side = c.contains('k');
        board.castling.black_queen_side = c.contains('q');
        board
    }

    #[test]
    fn starting_position() {
        let b = Board::new();
        assert_eq!(perft(&b, 1), 20);
        assert_eq!(perft(&b, 2), 400);
        assert_eq!(perft(&b, 3), 8_902);
        assert_eq!(perft(&b, 4), 197_281);
    }

    #[test]
    fn kiwipete_castling_and_pins() {
        let b = from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -");
        assert_eq!(perft(&b, 1), 48);
        assert_eq!(perft(&b, 2), 2_039);
        assert_eq!(perft(&b, 3), 97_862);
    }

    #[test]
    fn en_passant_endgame() {
        let b = from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -");
        assert_eq!(perft(&b, 1), 14);
        assert_eq!(perft(&b, 2), 191);
        assert_eq!(perft(&b, 3), 2_812);
        assert_eq!(perft(&b, 4), 43_238);
    }

    #[test]
    fn promotions() {
        let b = from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq -");
        assert_eq!(perft(&b, 1), 6);
        assert_eq!(perft(&b, 2), 264);
        assert_eq!(perft(&b, 3), 9_467);
    }
}
