//! # board.rs: the state of the game at one moment
//!
//! A `Board` remembers everything needed to continue the game:
//! where every piece stands, whose turn it is, who may still castle,
//! and whether an en passant capture is possible right now.
//!
//! New ideas in this file:
//! - `Option<T>`: a square holds `Some(piece)` or `None` (empty). Rust has no `null`.
//! - 2D arrays: `[[Option<Piece>; 8]; 8]` = 8 rows of 8 squares.
//! - `type` aliases: giving a short name to a longer type.
//! - `&self` vs `&mut self` methods: read the board vs change it.
//! - `use crate::...`: borrowing names from our other files.

use crate::piece::{Color, Kind, Piece};

/// A square on the board as (row, col), both 0..=7.
/// row 0 = rank 1 (White's side), col 0 = file "a".
/// So "e2" is (1, 4) and "e8" is (7, 4).
pub type Square = (usize, usize);

/// Who may still castle. Moving the king or a rook takes these away forever.
#[derive(Clone, Copy, Debug)]
pub struct CastlingRights {
    pub white_king_side: bool,
    pub white_queen_side: bool,
    pub black_king_side: bool,
    pub black_queen_side: bool,
}

/// The whole game state. `Clone` lets us copy a full board, which we use
/// for two things: trying a move "on a copy" to see if it leaves our king
/// in check, and remembering old boards so `undo` can go back.
#[derive(Clone, Debug)]
pub struct Board {
    pub squares: [[Option<Piece>; 8]; 8],
    pub turn: Color,
    pub castling: CastlingRights,
    /// If the last move was a pawn jumping two squares, this is the square
    /// it jumped OVER. An enemy pawn may capture onto it (en passant).
    pub en_passant: Option<Square>,
    /// Pieces taken so far, for the side panel.
    pub captured: Vec<Piece>,
}

impl Board {
    /// The starting position.
    pub fn new() -> Board {
        // Start with an empty 8x8 grid. `[None; 8]` works because
        // `Option<Piece>` is `Copy` (Piece derives Copy).
        let mut squares = [[None; 8]; 8];

        // The back row, from file a to file h.
        let back_row = [
            Kind::Rook,
            Kind::Knight,
            Kind::Bishop,
            Kind::Queen,
            Kind::King,
            Kind::Bishop,
            Kind::Knight,
            Kind::Rook,
        ];

        // `.iter().enumerate()` gives (index, &value) pairs, like Python's enumerate().
        for (col, kind) in back_row.iter().enumerate() {
            // `*kind`: the iterator gives a reference `&Kind`, `*` reads the value.
            squares[0][col] = Some(Piece::new(*kind, Color::White));
            squares[1][col] = Some(Piece::new(Kind::Pawn, Color::White));
            squares[6][col] = Some(Piece::new(Kind::Pawn, Color::Black));
            squares[7][col] = Some(Piece::new(*kind, Color::Black));
        }

        Board {
            squares,
            turn: Color::White,
            castling: CastlingRights {
                white_king_side: true,
                white_queen_side: true,
                black_king_side: true,
                black_queen_side: true,
            },
            en_passant: None,
            captured: Vec::new(),
        }
    }

    /// What is on a square? `&self` = we only look, we don't change anything.
    pub fn get(&self, sq: Square) -> Option<Piece> {
        self.squares[sq.0][sq.1]
    }

    /// Put something (or nothing) on a square. `&mut self` = this changes the board.
    pub fn set(&mut self, sq: Square, piece: Option<Piece>) {
        self.squares[sq.0][sq.1] = piece;
    }

    /// Where is this side's king? Every legal position has exactly one.
    pub fn find_king(&self, color: Color) -> Square {
        for row in 0..8 {
            for col in 0..8 {
                // `if let` = "if this matches the pattern, unpack it".
                // Here: if the square holds Some(piece) and it's our king.
                if let Some(p) = self.squares[row][col] {
                    if p.kind == Kind::King && p.color == color {
                        return (row, col);
                    }
                }
            }
        }
        // Only reachable if the board is broken. `panic!` stops the program
        // with a message: a bug, not a normal error.
        panic!("no {} king on the board", color.name());
    }

    /// Is `sq` attacked by any piece of colour `by`?
    /// This one function answers "am I in check?", "can I castle through here?"
    /// and "does this move leave my king hanging?".
    ///
    /// Trick: instead of looping over every enemy piece, we look OUTWARD from
    /// the square, like a lighthouse: "is there an enemy knight a knight-jump
    /// away? an enemy rook along this line?" and so on.
    pub fn is_attacked(&self, sq: Square, by: Color) -> bool {
        let (row, col) = (sq.0 as i32, sq.1 as i32);

        // A tiny helper closure: the piece at (r, c), or None when off the board.
        // Closures are functions you write inline: |inputs| body.
        let at = |r: i32, c: i32| -> Option<Piece> {
            if on_board(r, c) {
                self.squares[r as usize][c as usize]
            } else {
                None
            }
        };
        // Another closure: "is there a piece of colour `by` and this kind at (r, c)?"
        let enemy_is = |r: i32, c: i32, kind: Kind| -> bool {
            at(r, c) == Some(Piece::new(kind, by))
        };

        // 1. Pawns. White pawns attack upward (+1 row), so a WHITE pawn that
        //    attacks our square sits one row BELOW it. Black is the reverse.
        let pawn_row = if by == Color::White { row - 1 } else { row + 1 };
        if enemy_is(pawn_row, col - 1, Kind::Pawn) || enemy_is(pawn_row, col + 1, Kind::Pawn) {
            return true;
        }

        // 2. Knights: the 8 L-shaped jumps.
        for (dr, dc) in KNIGHT_JUMPS {
            if enemy_is(row + dr, col + dc, Kind::Knight) {
                return true;
            }
        }

        // 3. The enemy king (one step in any direction).
        for (dr, dc) in KING_STEPS {
            if enemy_is(row + dr, col + dc, Kind::King) {
                return true;
            }
        }

        // 4. Sliding pieces. Walk along each line until we hit something.
        //    Straight lines: a rook or queen there attacks us.
        //    Diagonals: a bishop or queen there attacks us.
        for (dr, dc) in ROOK_DIRS {
            if let Some(p) = first_piece_on_ray(self, row, col, dr, dc) {
                if p.color == by && (p.kind == Kind::Rook || p.kind == Kind::Queen) {
                    return true;
                }
            }
        }
        for (dr, dc) in BISHOP_DIRS {
            if let Some(p) = first_piece_on_ray(self, row, col, dr, dc) {
                if p.color == by && (p.kind == Kind::Bishop || p.kind == Kind::Queen) {
                    return true;
                }
            }
        }

        false
    }

    /// Is `color`'s king in check right now?
    pub fn in_check(&self, color: Color) -> bool {
        self.is_attacked(self.find_king(color), color.opposite())
    }

    /// Material balance from White's point of view (+3 = White is a knight up).
    pub fn material(&self) -> i32 {
        let mut score = 0;
        for row in self.squares.iter() {
            // `.flatten()` skips the `None`s and unpacks the `Some`s.
            for p in row.iter().flatten() {
                if p.color == Color::White {
                    score += p.value();
                } else {
                    score -= p.value();
                }
            }
        }
        score
    }
}

// ---------------------------------------------------------------------------
// Direction tables. `pub const` arrays: fixed data the whole program shares.
// Each pair is (row change, col change).
// ---------------------------------------------------------------------------

pub const KNIGHT_JUMPS: [(i32, i32); 8] = [
    (2, 1), (2, -1), (-2, 1), (-2, -1),
    (1, 2), (1, -2), (-1, 2), (-1, -2),
];

pub const KING_STEPS: [(i32, i32); 8] = [
    (1, 0), (-1, 0), (0, 1), (0, -1),
    (1, 1), (1, -1), (-1, 1), (-1, -1),
];

pub const ROOK_DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
pub const BISHOP_DIRS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

/// Is (r, c) inside the 8x8 board? We use `i32` here (not `usize`) because
/// stepping left from column 0 gives -1, and `usize` can't be negative.
pub fn on_board(r: i32, c: i32) -> bool {
    (0..8).contains(&r) && (0..8).contains(&c)
}

/// Walk from (row, col) in direction (dr, dc) and return the first piece we
/// bump into, or `None` if we fall off the board first.
fn first_piece_on_ray(board: &Board, row: i32, col: i32, dr: i32, dc: i32) -> Option<Piece> {
    let (mut r, mut c) = (row + dr, col + dc);
    while on_board(r, c) {
        if let Some(p) = board.squares[r as usize][c as usize] {
            return Some(p);
        }
        r += dr;
        c += dc;
    }
    None
}

/// "e2" -> Some((1, 4)). Anything else -> None.
pub fn parse_square(text: &str) -> Option<Square> {
    let bytes = text.as_bytes(); // the text as raw bytes: b'e', b'2'
    if bytes.len() != 2 {
        return None;
    }
    let file = bytes[0].to_ascii_lowercase();
    let rank = bytes[1];
    // `b'a'..=b'h'` is a range of bytes, `matches!` checks against a pattern.
    if !matches!(file, b'a'..=b'h') || !matches!(rank, b'1'..=b'8') {
        return None;
    }
    // Letters and digits are numbers underneath: b'e' - b'a' = 4.
    Some(((rank - b'1') as usize, (file - b'a') as usize))
}

/// (1, 4) -> "e2". The reverse of `parse_square`.
pub fn square_name(sq: Square) -> String {
    let file = (b'a' + sq.1 as u8) as char;
    let rank = (b'1' + sq.0 as u8) as char;
    format!("{}{}", file, rank)
}
