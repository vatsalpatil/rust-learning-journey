# 🦀 Rust Learning Journey

Rust programs I write while learning the language, for fun and out of curiosity. Each part is a small, runnable program with comments that explain what I learned.

📍 **What's next:** see the step-by-step [LEARNING_PLAN.md](LEARNING_PLAN.md).

## Part 5: Rust Chess ♜

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/chess_game_demo.mp4

A complete two-player chess game in the terminal: coloured board, side panel (turn, captured pieces, material, move list), and every official rule: check, checkmate, stalemate, castling, en passant and promotion. Plus `moves e2` to light up where a piece can go, and `undo`. The rules are verified with standard perft move-count tests.

**Concepts covered**
- Splitting a program into **modules**: `piece.rs`, `board.rs`, `moves.rs`, `ui.rs` (`mod`, `pub`, `use crate::`)
- Your own types: `struct`, `enum` (including enums that carry data), `impl` with `&self` / `&mut self` methods
- `#[derive(Clone, Copy, PartialEq, Debug)]`, and why `Piece` is `Copy` but `Board` is only `Clone`
- `Option` everywhere: `if let`, `let ... else`, `matches!` with guards, `unwrap_or`, `and_then`
- Closures with `.retain`, `.filter`, `.map`, `.find`, `.collect`, plus slices `&[T]`
- ANSI escape codes for a 24-bit colour terminal UI
- Unit tests with `#[test]` and perft

**Run it**
```bash
cargo run --bin chess_game
cargo test --release --bin chess_game   # rule tests
```

Deep dive: [`src/Chess_Game/Chess_Game_README.md`](src/Chess_Game/Chess_Game_README.md)

## Part 4: Simple Banking System 🏦

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/banking_system_demo.mp4

"Rusty Bank": log in with a PIN (3 tries), then manage 3 accounts (Savings, Current, Salary): check balances, deposit, withdraw, transfer between accounts, see the transaction history (with the balance after each one) and change the PIN. Rules: ₹2000 daily cash limit, and Savings must keep ₹500.

**Concepts covered**
- `const` values (the PIN, the attempt limit, the account names)
- Arrays `[f64; 3]` for the balances, and `usize` indexes
- `Vec<String>` + `.push()` + `format!` for the transaction history, `.iter().enumerate()` to print it
- Lending one balance with `&mut balances[i]` so a function can change it, and `*` to reach it
- Functions that return `bool`, `!` (not), `if` guards inside `match`
- Transfer = `withdraw` + `deposit` reused; no negative amounts, no overdraft
- Why the PIN is `let mut`, not `const`; checking a PIN with `.chars().all(...)`
- `if / else` that gives back a value (the minimum balance rule)

**Run it** (starting PIN: `1234`)
```bash
cargo run --bin banking_system
```

Source: [`src/Banking_System/Banking_System.rs`](src/Banking_System/Banking_System.rs)

## Part 3: Multiplication Table & FizzBuzz 🔁

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/loops_fizzbuzz_demo.mp4

A "Loops Playground" menu: a multiplication table, the classic FizzBuzz puzzle, and a rocket countdown.

**Concepts covered**
- `for` loops over ranges: `1..=10` (10 included) vs `1..10`
- `while` loops and `-=`
- The remainder operator `%` (and why FizzBuzz checks 15 first)
- `.rev()` to count backwards, `print!` vs `println!`
- `return` inside a loop, functions that return nothing, `{:>4}` alignment

**Run it**
```bash
cargo run --bin loops_fizzbuzz
```

Source: [`src/Loops_FizzBuzz/Loops_FizzBuzz.rs`](src/Loops_FizzBuzz/Loops_FizzBuzz.rs)

## Part 2: Temperature Converter 🌡️

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/temperature_converter_demo.mp4

A menu program that converts between Celsius, Fahrenheit and Kelvin until you choose Quit.

**Concepts covered**
- Writing my own functions with parameters and return values (`fn name(x: f64) -> f64`)
- The last line without `;` is the return value
- Reusing functions inside functions (F → C → K)
- `f64` decimals vs whole numbers (and why `9.0`, not `9`)
- `if / else if / else`, `==`, `!=`, `&&`, `||`, `matches!`
- Tuples: one `match` gives back `(result, from, to)`; `unreachable!()`
- Formatting decimals with `{:.2}`

**Run it**
```bash
cargo run --bin temperature_converter
```

Source: [`src/Temperature_Converter/Temperature_Converter.rs`](src/Temperature_Converter/Temperature_Converter.rs)

## Part 1: Guessing Game 🎯

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/guessing_game_demo.mp4

The computer picks a secret number from 1 to 100. You keep guessing, and it tells you whether your guess is too small or too big, until you hit the number.

**Concepts covered**
- `let` vs `let mut`: variables are immutable by default
- Reading input with `io::stdin().read_line(&mut guess)` (mutable references)
- Using an external crate: [`rand`](https://crates.io/crates/rand)
- `.trim().parse()` with `match` on `Ok` / `Err` to handle bad input gracefully
- Shadowing (`guess` goes from `String` to `u32`)
- `.cmp()` and the `Ordering` enum
- `loop`, `continue` and `break`

**Run it**
```bash
cargo run --bin guessing_game
```

Source: [`src/Guessing_Game/Guessing_Game.rs`](src/Guessing_Game/Guessing_Game.rs)

## Part 0: Hello World 👋

```bash
cargo run --bin hello_world
```

## Requirements
- [Rust](https://www.rust-lang.org/tools/install) (edition 2024)

## Posts
Everything I share on LinkedIn and X is logged in [SOCIAL_POSTS.md](SOCIAL_POSTS.md).
