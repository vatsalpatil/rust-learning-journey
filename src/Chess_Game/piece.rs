//! # piece.rs: what a chess piece IS
//!
//! This file only describes data. It has no rules about how pieces move
//! (that lives in `moves.rs`) and no drawing code (that lives in `ui.rs`).
//!
//! New ideas in this file:
//! - `enum`: a type that is exactly ONE of a fixed list of options (White OR Black).
//! - `struct`: a type that groups several values together (a kind AND a colour).
//! - `impl`: attaching functions ("methods") to our own types.
//! - `#[derive(...)]`: asking the compiler to write common code for us.
//! - `pub`: making something visible to the other files (modules).

/// The two sides. A value of type `Color` is always exactly one of these.
///
/// `#[derive(...)]` asks Rust to auto-generate some abilities:
/// - `Clone, Copy`: the value is tiny, so copying it is free (like an `i32`).
///   Without `Copy`, passing a `Color` to a function would MOVE it away.
/// - `PartialEq, Eq`: lets us compare with `==` and `!=`.
/// - `Debug`: lets us print it with `{:?}` while testing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Black,
}

impl Color {
    /// The other side. `self` is the colour we call it on: `Color::White.opposite()`.
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }

    /// A human-friendly name. `&'static str` means "text that lives for the
    /// whole program" (it is baked into the .exe), so we can return it freely.
    pub fn name(self) -> &'static str {
        match self {
            Color::White => "White",
            Color::Black => "Black",
        }
    }
}

/// The six kinds of chess piece.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

/// One piece = a kind + a colour, grouped in a `struct`.
/// `pub` on each field lets other files read `piece.kind` and `piece.color`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub kind: Kind,
    pub color: Color,
}

impl Piece {
    /// A "constructor": a normal function that builds a `Piece`.
    /// It has no `self`, so we call it as `Piece::new(Kind::Rook, Color::White)`.
    pub fn new(kind: Kind, color: Color) -> Piece {
        // Field init shorthand: `kind` means `kind: kind`.
        Piece { kind, color }
    }

    /// The Unicode chess symbol. We use the solid shapes for BOTH sides and
    /// let `ui.rs` paint them white or black, which looks much clearer on
    /// coloured squares than the hollow "white" symbols.
    pub fn symbol(&self) -> char {
        match self.kind {
            Kind::King => '♚',
            Kind::Queen => '♛',
            Kind::Rook => '♜',
            Kind::Bishop => '♝',
            Kind::Knight => '♞',
            Kind::Pawn => '♟',
        }
    }

    /// Classic material values, used to show who is ahead (+3, -1, ...).
    pub fn value(&self) -> i32 {
        match self.kind {
            Kind::Pawn => 1,
            Kind::Knight | Kind::Bishop => 3, // `|` = "either of these"
            Kind::Rook => 5,
            Kind::Queen => 9,
            Kind::King => 0, // the king is never captured
        }
    }
}
