# Part 5: Rust Chess ♜

A complete **two-player chess game in the terminal**, with a coloured board, a side panel and every official move rule: check, checkmate, stalemate, castling, en passant and promotion. There's also `undo`, plus a `moves e2` command that lights up where a piece can go.

**Run:** `cargo run --bin chess_game`
**Test the rules:** `cargo test --release --bin chess_game`
**Demo:** [`../../assets/chess_game_demo.mp4`](../../assets/chess_game_demo.mp4)

```
   ♜  R U S T   C H E S S  ♜

    a  b  c  d  e  f  g  h         Turn  ● Black  CHECK!
 8  ♜     ♝  ♛  ♚  ♝     ♜  8
 7  ♟  ♟  ♟  ♟     ♛  ♟  ♟  7      Taken by White  ♟
 6        ♞        ♞        6      Taken by Black  -
 5              ♟           5      Material        White +1
 4        ♝     ♟           4
 3                          3      Moves
 2  ♟  ♟  ♟  ♟     ♟  ♟  ♟  2         1. ♟e2-e4       ♟e7-e5
 1  ♜  ♞  ♝     ♚     ♞  ♜  1         2. ♛d1-h5       ♞b8-c6
    a  b  c  d  e  f  g  h            3. ♝f1-c4       ♞g8-f6
                                      4. ♛h5xf7#

  ★ CHECKMATE! White wins ★
```
*(In the real terminal the squares are steel and sky blue, the last move is gold and a king in check turns red.)*

> **Why chess for Part 5?** It's a big jump from the banking system, and on purpose. Chess *needs* the ideas that come next in Rust: your own types (`struct`, `enum`), `Option`, methods, and splitting code into files. Every one of those shows up here for a real reason, not as an exercise.

---

## Contents

1. [How to play](#-how-to-play)
2. [The big picture](#️-the-big-picture-read-this-first)
3. [New idea 1: modules, splitting code into files](#new-idea-1-modules-splitting-code-into-files)
4. [New idea 2: `enum`, one of a fixed list](#new-idea-2-enum-one-of-a-fixed-list)
5. [New idea 3: `struct`, grouping values](#new-idea-3-struct-grouping-values)
6. [New idea 4: `impl` and methods](#new-idea-4-impl-and-methods-self-vs-mut-self)
7. [New idea 5: `#[derive]`, `Copy` vs `Clone`](#new-idea-5-derive-copy-vs-clone)
8. [New idea 6: `Option`, Rust's answer to `None`](#new-idea-6-option-rusts-answer-to-none)
9. [New idea 7: enums that carry data](#new-idea-7-enums-that-carry-data-the-command-type)
10. [New idea 8: closures and list methods](#new-idea-8-closures-and-list-methods)
11. [The chess engine, deep dive](#-the-chess-engine-deep-dive)
12. [The terminal UI, deep dive](#-the-terminal-ui-deep-dive)
13. [Testing the rules with perft](#-testing-the-rules-with-perft)
14. [Common mistakes, with REAL compiler errors](#-common-mistakes-with-real-compiler-errors)
15. [Python ↔ Rust cheat sheet](#-python--rust-cheat-sheet-for-this-part)
16. [Glossary](#-glossary)
17. [Challenges](#️-challenges)

---

## 🎮 How to play

| You type | What happens |
|---|---|
| `e2 e4` / `e2e4` / `e2-e4` | Move the piece on e2 to e4 |
| `e1 g1` | Castle king side (move the king two squares) |
| `e7 e8` | Promote to a queen (automatic) |
| `e7 e8 n` | Promote to a knight (`q` `r` `b` `n`) |
| `moves e2` | Light up every square the piece on e2 can go to |
| `undo` | Take back the last move |
| `help` | Show the rules |
| `quit` | Leave the game |

Squares are named like on a real board: **files** (columns) `a`–`h` from left to right, **ranks** (rows) `1`–`8` from White's side up.

> **Windows tip:** use **Windows Terminal** or the VS Code terminal. They understand the colour codes. The very old `cmd.exe` window may show strange `←[48;2;...` text instead.

---

# 🗺️ The big picture (read this first)

## The files, and what each one knows

```
 Chess_Game.rs  ── the game loop: read → understand → act → draw
     │
     ├── ui.rs      draws the board + panel          (knows: Board, Move, Piece)
     ├── moves.rs   rules: legal moves, playing one  (knows: Board, Piece)
     ├── board.rs   state + "is this square attacked?" (knows: Piece)
     └── piece.rs   Color, Kind, Piece               (knows: nothing else)
```

Each file only depends on the files **below** it. `piece.rs` doesn't know a board exists; `board.rs` doesn't know about drawing. This is the main lesson of splitting code: **each file has one job**, so when castling is broken you know to look in `moves.rs`, and when the colours are ugly, in `ui.rs`.

## The game's memory (inside `main`)

| Variable | Type | What it holds |
|---|---|---|
| `board` | `Board` | The current position |
| `history` | `Vec<(Board, Option<Move>)>` | Every earlier position, for `undo` |
| `log` | `Vec<String>` | The move list: `"♞g1-f3"`, ... |
| `last_move` | `Option<Move>` | Highlighted in gold (`None` at the start) |
| `hints` | `Vec<Square>` | Green squares after `moves e2` |
| `message` | `String` | The line under the board |

## The game loop

```
loop:
  1. legal = all legal moves for the side to move
  2. no legal moves?  → in check: CHECKMATE   not in check: STALEMATE   → stop
  3. draw the board, the panel and the message
  4. read a line → parse_command → a Command
  5. match the command:
       Move      → is it in `legal`? yes: play it.  no: explain why not
       ShowMoves → fill `hints`
       Undo      → pop `history`
       Help/Quit/Invalid → message / stop / error
```

Notice step 1: the game **never** asks "is this move legal?" piece by piece. It builds the full list of legal moves once, and the player's move must simply be *in that list*. That single idea makes the rest of the program simple.

---

# 📖 The new Rust ideas

## New idea 1: modules, splitting code into files

At the top of `Chess_Game.rs`:

```rust
mod board;
mod moves;
mod piece;
mod ui;
```

`mod board;` tells Rust: *"there is a module called `board`; its code is in `board.rs` next to me."* Rust doesn't find files on its own like Python does; you **declare** every module.

Then, to use something from another module:

```rust
use board::{parse_square, square_name, Board, Square};   // in Chess_Game.rs
use crate::piece::{Color, Kind, Piece};                  // in board.rs
```

- `crate` = "the root of this program" (the file with `main`). `crate::piece` is the `piece` module wherever you are.
- `{A, B, C}` imports several names at once.

### `pub`: private by default

Everything in Rust is **private to its module** unless you mark it `pub`:

```rust
pub struct Piece {
    pub kind: Kind,     // other files can read piece.kind
    pub color: Color,
}

fn first_piece_on_ray(...)   // no pub: only board.rs can call this helper
```

> **🐍 Python comparison:** Python has no real privacy. `_name` is only a polite hint. In Rust, using a non-`pub` item from another file is a compile error (see Mistake 4).

---

## New idea 2: `enum`, one of a fixed list

```rust
pub enum Color {
    White,
    Black,
}

pub enum Kind { Pawn, Knight, Bishop, Rook, Queen, King }
```

A `Color` is **always exactly one** of `White` or `Black`. Never `"white"`, `"Whte"`, `3` or `None`. Compare with storing colours as strings in Python, where a typo like `"whtie"` silently breaks the game.

Enums go hand in hand with `match`, and `match` must handle **every** option:

```rust
pub fn opposite(self) -> Color {
    match self {
        Color::White => Color::Black,
        Color::Black => Color::White,
    }
}
```

Forget an option and the program doesn't compile (Mistake 1). Later, if you added a third colour, the compiler would show you *every* `match` that needs updating.

You can match several options with `|`:

```rust
Kind::Knight | Kind::Bishop => 3,
```

---

## New idea 3: `struct`, grouping values

An enum is "one OF these". A struct is "all OF these together":

```rust
pub struct Piece {
    pub kind: Kind,
    pub color: Color,
}
```

Create one with `Piece { kind: Kind::Rook, color: Color::White }`, and read the fields with `piece.kind`.

The big struct is the whole game state:

```rust
pub struct Board {
    pub squares: [[Option<Piece>; 8]; 8],  // 8 rows of 8 squares
    pub turn: Color,                       // whose move
    pub castling: CastlingRights,          // a struct INSIDE a struct
    pub en_passant: Option<Square>,
    pub captured: Vec<Piece>,
}
```

`[[Option<Piece>; 8]; 8]` reads from the inside out: a square holds an `Option<Piece>`; a row is 8 of those; the board is 8 rows. `squares[1][4]` is row 1, column 4: **e2**.

### `type`: a nickname for a type

```rust
pub type Square = (usize, usize);   // (row, col)
```

`Square` is just a tuple, but writing `fn get(&self, sq: Square)` explains itself much better than `fn get(&self, sq: (usize, usize))`.

---

## New idea 4: `impl` and methods (`&self` vs `&mut self`)

`impl Board { ... }` attaches functions to `Board`. There are three kinds:

```rust
impl Board {
    pub fn new() -> Board { ... }                       // no self: a "constructor"
    pub fn get(&self, sq: Square) -> Option<Piece> {...} // &self: only LOOKS
    pub fn set(&mut self, sq: Square, p: Option<Piece>) // &mut self: CHANGES the board
}
```

| Signature | Call it like | Meaning |
|---|---|---|
| `fn new() -> Board` | `Board::new()` | Builds a new value |
| `fn get(&self, ..)` | `board.get(sq)` | Borrows the board to read it |
| `fn set(&mut self, ..)` | `board.set(sq, p)` | Borrows the board to change it (`board` must be `let mut`) |

This is the same `&` / `&mut` lending from Part 4 (`&mut balances[i]`), now written as `self`. **The signature tells you, before reading the body, whether a method can change the board.** `is_attacked(&self, ...)` promises it never moves a piece.

> **🐍 Python comparison:** `self` is like Python's `self`, but Python's `self` can always change the object. Rust makes you say which.

---

## New idea 5: `#[derive]`, `Copy` vs `Clone`

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece { ... }

#[derive(Clone, Debug)]
pub struct Board { ... }
```

`derive` asks the compiler to write standard code for you:

| Derive | Gives you |
|---|---|
| `PartialEq`, `Eq` | `==` and `!=` |
| `Debug` | printing with `{:?}`, like `format!("{:?}", p.kind)` → `Knight` |
| `Clone` | `.clone()`: an explicit full copy |
| `Copy` | copying happens **automatically** on assignment and calls |

### Why `Piece` is `Copy` but `Board` is only `Clone`

- A `Piece` is two tiny enums: copying it is as cheap as copying an `i32`. So `Copy` makes it behave like a number. You can pass it around freely.
- A `Board` contains a `Vec` (the captured pieces), which lives on the heap. Copying it means allocating memory, so Rust forbids **silent** copies. You must write `.clone()` and see the cost.

Without `Copy`, giving a value to a function **moves** it, and the old variable can't be used again (Mistake 2). That's **ownership**, the core Rust idea we'll study properly later. Here you meet it in the wild.

The engine clones boards on purpose, twice:

```rust
let mut copy = board.clone();       // try a move without touching the real board
history.push((board.clone(), previous));  // remember the position for undo
```

---

## New idea 6: `Option`, Rust's answer to `None`

Rust has **no `null`**. When something might be missing, the type says so: `Option<T>` is either `Some(value)` or `None`.

| Where | Type | `None` means |
|---|---|---|
| A square | `Option<Piece>` | empty square |
| `en_passant` | `Option<Square>` | no en passant possible right now |
| `Move.promotion` | `Option<Kind>` | not a promotion |
| `last_move` | `Option<Move>` | no move played yet |
| `parse_square("z9")` | `Option<Square>` | not a real square |

You can't use an `Option<Piece>` as a `Piece` (Mistake 3). You must unpack it, and Rust gives you several ways:

```rust
// 1. match: handle both cases
match board.get(to) {
    None => true,
    Some(p) => p.color != me,
}

// 2. if let: only care about Some
if let Some(p) = self.squares[row][col] {
    if p.kind == Kind::King && p.color == color { return (row, col); }
}

// 3. let ... else: unpack, or leave early
let Some(piece) = board.squares[row][col] else {
    continue;    // empty square: skip it
};

// 4. helpers
promotion.unwrap_or(Kind::Queen)       // value, or a default
board.get(to).is_none()                // just ask
compact.get(0..2).and_then(parse_square) // chain two "might fail" steps
```

### Patterns with conditions: `matches!` and guards

```rust
let enemy_there = matches!(board.get(to), Some(p) if p.color != me);
```

Read it as: *"does `board.get(to)` look like `Some(p)` where `p` is an enemy?"* The `if` inside a pattern is a **guard**, the same as Part 4's `match` guards.

> **🐍 Python comparison:** in Python, `board[r][c]` might be `None` and you find out with an `AttributeError` at runtime. In Rust, forgetting to check is a compile error.

---

## New idea 7: enums that carry data (the `Command` type)

Enums can hold values inside each option:

```rust
enum Command {
    Move(Square, Square, Option<Kind>),  // from, to, promotion
    ShowMoves(Square),
    Undo,
    Help,
    Quit,
    Invalid(String),                      // the error message
}
```

`parse_command` turns messy text into this clean type, and `main` just matches on it:

```rust
match parse_command(&input) {
    Command::Quit => break,
    Command::ShowMoves(from) => { /* `from` is unpacked for us */ }
    Command::Move(from, to, promotion) => { ... }
    Command::Invalid(text) => message = ui::error(&text),
    ...
}
```

This is a very common Rust design: **turn input into an enum first, then act on it**. Parsing and acting live in separate places, and `match` guarantees every command is handled.

Matching a **tuple** of two Options at once is neat too:

```rust
match (from, to) {
    (Some(f), Some(t)) => Command::Move(f, t, promotion),
    _ => Command::Invalid("Squares go from a1 to h8".to_string()),
}
```

---

## New idea 8: closures and list methods

A **closure** is a small function written inline: `|inputs| body`. It can use variables from around it.

```rust
// Keep only moves that don't leave my king in check.
moves.retain(|mv| {
    let mut copy = board.clone();
    apply_move(&mut copy, *mv);
    !copy.in_check(me)          // the closure "sees" `board` and `me`
});

// Squares the piece on `from` can reach.
hints = legal.iter()
    .filter(|m| m.from == from)  // keep matching moves
    .map(|m| m.to)               // keep only the target square
    .collect();                  // gather into a Vec<Square>

// Find the move the player typed.
let found = legal.iter().find(|m| m.from == from && m.to == to && ...);  // Option<&Move>

// Turn captured pieces into a string of symbols.
let symbols: String = board.captured.iter()
    .filter(|p| p.color == victim)
    .map(|p| p.symbol())
    .collect();
```

| Method | Python equivalent |
|---|---|
| `.filter(\|x\| ...)` | `[x for x in xs if ...]` |
| `.map(\|x\| ...)` | `[f(x) for x in xs]` |
| `.find(\|x\| ...)` | `next((x for x in xs if ...), None)` |
| `.retain(\|x\| ...)` | `xs[:] = [x for x in xs if ...]` |
| `.collect()` | `list(...)` / `"".join(...)` |
| `.chunks(2)` | `[xs[i:i+2] for i in range(0, len(xs), 2)]` |

---

# ♟️ The chess engine, deep dive

## Coordinates: from "e2" to `(1, 4)`

```
row 7 = rank 8   ♜ ♞ ♝ ♛ ♚ ♝ ♞ ♜
...
row 1 = rank 2   ♟ ♟ ♟ ♟ ♟ ♟ ♟ ♟
row 0 = rank 1   ♜ ♞ ♝ ♛ ♚ ♝ ♞ ♜
                 a b c d e f g h
                 col 0 ......... col 7
```

```rust
pub fn parse_square(text: &str) -> Option<Square> {
    let bytes = text.as_bytes();         // "e2" → [b'e', b'2']
    ...
    Some(((rank - b'1') as usize, (file - b'a') as usize))
}
```

Letters are numbers underneath: `b'e' - b'a'` = `101 - 97` = `4`. `b'2' - b'1'` = `1`. So "e2" → `(1, 4)`.

### Why `i32` sometimes and `usize` other times?

Array indexes must be `usize` (never negative). But walking "one step left" from column 0 gives `-1`. So the move code does its arithmetic in `i32`, checks `on_board(r, c)`, and only then converts with `as usize`. If you skip the check, Rust stops the program with "index out of bounds" instead of quietly reading garbage memory (which C would do).

## Direction tables

Instead of writing eight `if`s for a knight, the jumps are data:

```rust
pub const KNIGHT_JUMPS: [(i32, i32); 8] = [
    (2, 1), (2, -1), (-2, 1), (-2, -1),
    (1, 2), (1, -2), (-1, 2), (-1, -2),
];
pub const ROOK_DIRS:   [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
pub const BISHOP_DIRS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
```

Then two helpers cover five piece types:

| Helper | Used by | How it works |
|---|---|---|
| `step_moves` | knight, king | try each offset **once** |
| `slide_moves` | bishop, rook, queen | repeat each direction until blocked |

A queen is simply `ROOK_DIRS` + `BISHOP_DIRS`. Both helpers take `&[(i32, i32)]`, a **slice**: "a borrowed view of an array of any length".

## Sliding until blocked

```rust
while on_board(r, c) {
    match board.get(to) {
        None => moves.push(...),          // empty: keep going
        Some(p) => {
            if p.color != me { moves.push(...) }  // enemy: capture, then stop
            break;                                 // any piece: blocked
        }
    }
    r += dr; c += dc;
}
```

## Legal moves: "try it on a copy"

Checking for pins, checks and "can't move into check" one case at a time would be hundreds of lines. Instead:

```
pseudo_moves  =  every move the pieces CAN make
legal_moves   =  pseudo_moves, minus the ones that leave my king attacked
```

```rust
moves.retain(|mv| {
    let mut copy = board.clone();
    apply_move(&mut copy, *mv);
    !copy.in_check(me)
});
```

This one filter handles all of these:
- a **pinned** piece can't move off the pin line (it would expose the king),
- when you're **in check** you must block, capture or run,
- the king can't step **into** check.

It's slower than clever code, but chess has only ~30 moves per position, so it's instant. *Correct and simple first, fast later.*

## "Is this square attacked?": the lighthouse trick

`is_attacked(sq, by)` drives check, checkmate, castling and legality. Instead of generating all enemy moves, it looks **outward** from the square:

```
        ↖  ↑  ↗        1. an enemy pawn diagonally in front of us?
     ♘     |     ♘     2. an enemy knight one L-jump away?
        ←  sq  →       3. the enemy king one step away?
     ♘     |     ♘     4. along each straight line: first piece a rook/queen?
        ↙  ↓  ↘        5. along each diagonal: first piece a bishop/queen?
```

Pawns are the tricky one: a **white** pawn attacks *upward*, so a white pawn attacking our square sits one row **below** it:

```rust
let pawn_row = if by == Color::White { row - 1 } else { row + 1 };
```

## The special rules

### Castling

The king jumps two squares toward a rook and the rook hops over it. `castling_moves` only adds the move if **all** of this holds:

| Condition | Code |
|---|---|
| King and that rook have never moved | `board.castling.white_king_side` etc. |
| Squares between them are empty | `empty(5) && empty(6)` |
| King not in check now | `board.is_attacked(from, enemy)` |
| King doesn't cross or land on an attacked square | `safe(5) && safe(6)` |

The rights are switched off in `apply_move` whenever a move starts **or ends** on e1, a1, h1 (or e8, a8, h8). Checking the end square too covers the sneaky case where **your rook is captured** in its corner.

### En passant

If a pawn jumps two squares and lands beside an enemy pawn, that enemy pawn may capture it *as if it had moved only one square*, but only on the very next move.

```
before:   . ♟ ♙ .     black pawn jumped d7→d5, next to the white pawn on e5
          en_passant = Some(d6)   ← the square it jumped over
after exd6:  the white pawn goes to d6, and the black pawn on d5 is removed
```

- After every two-step pawn move, `apply_move` stores the skipped square in `board.en_passant`; after any other move it's reset to `None`. That's how "only on the next move" is enforced.
- The victim isn't on the target square, so `apply_move` removes it from `(mv.from.0, mv.to.1)`: our starting row, the target column.

### Promotion

A pawn reaching the last rank becomes another piece. The move generator creates **four** moves (Q, R, B, N) for each promoting pawn move, and the player picks with a letter (`e7 e8 n`) or gets a queen by default:

```rust
let wanted = promotion.unwrap_or(Kind::Queen);
```

### Check, checkmate, stalemate

No extra rules are needed. Once `legal_moves` is correct:

| Legal moves | King attacked? | Result |
|---|---|---|
| some | no | normal turn |
| some | yes | **check** |
| none | yes | **checkmate** |
| none | no | **stalemate** (draw) |

## Undo: a stack of boards

```rust
history.push((board.clone(), previous));   // before every move
...
Some((old_board, old_last)) = history.pop()  // undo
```

A `Vec` used with `push` and `pop` is a **stack**: last in, first out. Saving the whole board (instead of "un-playing" the move) means undo can never get castling or en passant wrong.

---

# 🎨 The terminal UI, deep dive

## ANSI escape codes

Terminals treat text starting with the ESC character (`\x1b`) as a **command**, not as something to print:

| Code | Meaning |
|---|---|
| `\x1b[2J\x1b[H` | clear the screen, cursor to the top-left |
| `\x1b[48;2;R;G;Bm` | background colour = RGB |
| `\x1b[38;2;R;G;Bm` | text colour = RGB |
| `\x1b[1m` | bold |
| `\x1b[0m` | reset everything |

`ui.rs` wraps these in tiny functions so the drawing code reads like English:

```rust
fn bg((r, g, b): (u8, u8, u8)) -> String {
    format!("\x1b[48;2;{};{};{}m", r, g, b)
}
```

The parameter `(r, g, b): (u8, u8, u8)` **destructures** a tuple right in the function signature.

## Drawing a square

Each square is three characters: space, piece, space. The background is chosen by an `if` chain that **returns a value**, in priority order:

```rust
let colour = if in_check_king { CHECK }
    else if hints.contains(&sq) { if is_light { HINT_LIGHT } else { HINT_DARK } }
    else if was_last_move      { if is_light { LAST_LIGHT } else { LAST_DARK } }
    else if is_light { LIGHT } else { DARK };
```

`(row + col) % 2` decides light or dark, the same `%` from FizzBuzz in Part 3.

### Why the blue board? (a real bug story 🐛)

1. The first version used classic **wood** colours, and the white pieces almost disappeared on the cream squares.
2. So the board became **light and dark slate blue**. It looked great in the demo video, but on a real terminal **half of White's pieces showed up dark**: the ones on the light squares.

The cause wasn't Rust at all. Terminals such as VS Code's (and the terminal panel in the Claude app) have a **"minimum contrast ratio"** setting, 4.5 by default. When text is too close in brightness to its background, the terminal **secretly recolours the text** so it's readable. White on the light-blue square has a contrast of only **2.4**, so the terminal darkened those pieces.

**The fix:** every square has the *same medium brightness*, chosen so both pure white and pure black pieces have a contrast above 4.5 on it. The light and dark squares now differ by **shade** (steel blue vs sky blue) instead of by brightness. The highlights (gold last move, green hints, red check) follow the same rule. (A sand/slate version worked too, but blue looked better.)

```rust
const LIGHT: (u8, u8, u8) = (98, 120, 139); // steel: 4.59 vs white, 4.58 vs black
const DARK: (u8, u8, u8) = (60, 121, 181);  // sky:   4.57 vs white, 4.59 vs black
```

> **Lesson:** a program can be correct and still look wrong, because the environment it runs in changes things. Always test in the real terminal, not just in a screenshot.

Both sides use the *solid* symbols (♚♛♜), painted white or black, because the hollow ones (♔♕♖) look faint at terminal size.

## Board and panel side by side

Both are built as `Vec<String>` (one string per line) and zipped together:

```rust
let height = board_lines.len().max(panel.len());
for i in 0..height {
    let left = board_lines.get(i).map(|s| s.as_str()).unwrap_or(BLANK_BOARD_LINE);
    let right = panel.get(i).map(|s| s.as_str()).unwrap_or("");
    println!("{}     {}", left, right);
}
```

`.get(i)` returns `None` past the end instead of crashing, so the two columns can have different heights.

## The move list

`log.chunks(2)` groups half-moves into pairs, `[white, black]`, so they print as `1. ♟e2-e4   ♟e7-e5`. `saturating_sub(4)` shows only the last 4 pairs without ever going below zero.

---

# 🧪 Testing the rules with perft

How do you *know* a chess engine is right? Chess programmers count every possible game up to N moves deep (**perft**) for famous tricky positions, and publish the exact numbers. If yours match, your rules are right.

```rust
fn perft(board: &Board, depth: u32) -> u64 {
    if depth == 0 { return 1; }
    let mut total = 0;
    for mv in legal_moves(board) {
        let mut next = board.clone();
        apply_move(&mut next, mv);
        total += perft(&next, depth - 1);   // a function calling itself: recursion
    }
    total
}
```

| Test | Position | Checks | Depth → expected count |
|---|---|---|---|
| `starting_position` | the normal start | basic moves | 1 → 20, 2 → 400, 3 → 8,902, 4 → 197,281 |
| `kiwipete_castling_and_pins` | "Kiwipete" | castling, pins, everything | 1 → 48, 2 → 2,039, 3 → 97,862 |
| `en_passant_endgame` | rook & pawn endgame | en passant, discovered checks | 1 → 14 ... 4 → 43,238 |
| `promotions` | promotion-heavy | promotions, checks | 1 → 6, 2 → 264, 3 → 9,467 |

```
$ cargo test --release --bin chess_game
test moves::tests::promotions ... ok
test moves::tests::en_passant_endgame ... ok
test moves::tests::kiwipete_castling_and_pins ... ok
test moves::tests::starting_position ... ok
test result: ok. 4 passed; 0 failed
```

All four pass. Every count is exact, so the engine follows the official rules.

- `#[cfg(test)]` = this code only exists when running `cargo test`.
- `#[test]` marks a test function; `assert_eq!(a, b)` fails the test if `a != b`.
- `--release` turns on optimisations. The tests explore ~350,000 positions, which is much faster in release mode.

---

## 🧯 Common mistakes, with REAL compiler errors

These are the actual messages from `rustc`, shortened a little.

### Mistake 1: a `match` that forgets an option

```rust
match c { Color::White => "White" }    // forgot Black
```
```
error[E0004]: non-exhaustive patterns: `Color::Black` not covered
help: ensure that all possible cases are being handled by adding a match arm ...
  | match c { Color::White => "White", Color::Black => todo!() }
```
Rust refuses to run a program that could hit a case you never handled.

### Mistake 2: using a value after it moved (no `Copy`)

```rust
#[derive(PartialEq)]          // no Clone, Copy
enum Color { White, Black }
show(c);                      // c MOVES into show
if c == Color::White {}       // ...so it's gone here
```
```
error[E0382]: borrow of moved value: `c`
  |     - move occurs because `c` has type `Color`, which does not implement the `Copy` trait
  |                     - value moved here
  |                            ^ value borrowed here after move
```
**Fix:** `#[derive(Clone, Copy, PartialEq)]`. That's exactly why `Color`, `Kind`, `Piece` and `Move` derive `Copy`.

### Mistake 3: treating an `Option` like the value inside

```rust
let sq: Option<u8> = Some(3);
let n = sq + 1;
```
```
error[E0369]: cannot add `{integer}` to `Option<u8>`
```
**Fix:** unpack it first: `if let Some(v) = sq { v + 1 }`, or `sq.unwrap_or(0) + 1`.

### Mistake 4: forgetting `pub`

```rust
mod piece { pub struct Piece { kind: u8 } ... }   // the field isn't pub
println!("{}", p.kind);
```
```
error[E0616]: field `kind` of struct `Piece` is private
```
**Fix:** `pub kind: u8`. Making the *struct* `pub` doesn't make its *fields* `pub`.

### Mistake 5: copying a `Board` without `.clone()`

```rust
let copy = b;          // MOVES the board into `copy`
println!("{:?}", b);   // b is gone
```
```
error[E0382]: borrow of moved value: `b`
note: if `Board` implemented `Clone`, you could clone the value
  |   let copy = b;
  |              - you could clone this value
```
**Fix:** `#[derive(Clone)]` on `Board`, then `let copy = b.clone();`. The compiler even suggests it.

### Mistake 6 (logic, not compiler): forgetting the en passant victim

The first idea, "move the pawn to the target square", leaves the captured pawn on the board, because it sits *beside* the target, not on it. The perft test `en_passant_endgame` catches it: the counts come out wrong.

---

## 🐍 Python ↔ 🦀 Rust cheat sheet for this part

| Idea | Python | Rust |
|---|---|---|
| A fixed set of options | `class Color(Enum): WHITE = 1` | `enum Color { White, Black }` |
| A record | `@dataclass class Piece: kind; color` | `struct Piece { kind: Kind, color: Color }` |
| Methods | `def get(self, sq):` | `fn get(&self, sq: Square)` |
| Constructor | `__init__` | `fn new() -> Board` (just a convention) |
| Maybe-missing value | `None` or a piece | `Option<Piece>`: `None` / `Some(p)` |
| Copy an object | `copy.deepcopy(board)` | `board.clone()` |
| Import from a file | `from board import Board` | `mod board;` + `use board::Board;` |
| Private | `_helper` (only a hint) | no `pub` (enforced) |
| Filter a list | `[m for m in ms if m.frm == f]` | `ms.iter().filter(\|m\| m.from == f)` |
| Inline function | `lambda m: m.to` | `\|m\| m.to` |
| Unit test | `def test_x(): assert a == b` | `#[test] fn x() { assert_eq!(a, b); }` |

---

## 📚 Glossary

| Word | Meaning |
|---|---|
| **module** | A named section of code, usually one file. Declared with `mod`. |
| **`pub`** | "Public": visible outside its module. |
| **`crate`** | The whole program; `crate::` starts a path at its root. |
| **enum** | A type that is exactly one of a fixed list of variants. |
| **variant** | One option of an enum, like `Color::White` or `Command::Move(..)`. |
| **struct** | A type that groups named fields. |
| **`impl`** | A block that attaches methods to a type. |
| **method** | A function attached to a type, called with a dot: `board.get(sq)`. |
| **`Option<T>`** | `Some(value)` or `None`. Rust's safe replacement for null. |
| **derive** | Auto-generate standard abilities: `Clone`, `Copy`, `Debug`, `PartialEq`. |
| **move** | Giving a value away; the old variable can't be used after. |
| **`Copy`** | The value is duplicated automatically instead of moved. |
| **closure** | An inline function: `\|x\| x + 1`. |
| **slice** | A borrowed view of part or all of an array or Vec: `&[T]`. |
| **ANSI code** | A text command that changes terminal colours or the cursor. |
| **pseudo-legal move** | Follows piece movement, but may leave the king in check. |
| **perft** | Counting all move sequences to a depth, to test a move generator. |
| **recursion** | A function calling itself (`perft` calls `perft`). |

---

## 🏋️ Challenges

Try them yourself first! Each one only touches one or two files.

1. ⭐ **Flip the board** for Black's turn (`ui.rs`: loop rows `0..8` instead of `(0..8).rev()` when it's Black's move).
2. ⭐ **Show the last captured piece** in the message line ("Black took a Knight on f6").
3. ⭐⭐ **Fifty-move rule**: add a `halfmove_clock: u32` to `Board`, reset on pawn moves and captures, and declare a draw at 100.
4. ⭐⭐ **Insufficient material**: king vs king (or king + one bishop/knight) is a draw.
5. ⭐⭐⭐ **A random computer opponent**: pick a random move from `legal_moves` with the `rand` crate from Part 1.
6. ⭐⭐⭐ **A greedy computer**: pick the move that captures the most valuable piece (`Piece::value`).
