# 🦀 Rust Learning Journey

Rust programs I write while learning the language, for fun and out of curiosity. Each part is a small, runnable program with comments that explain what I learned.

🎓 **The plan is complete: all 21 parts are here.** The step-by-step path is in [LEARNING_PLAN.md](LEARNING_PLAN.md). Newest part first.

**Run all tests:** `cargo test`

## Part 21: The Dark Lighthouse (final project) 🗼

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/text_adventure_demo.mp4

A text adventure: a storm is coming, a ship is close to the rocks, and you have 20 turns to light the lighthouse. One of its tests plays the whole game.

**Concepts covered**
- Everything from the earlier parts in one program
- Text becomes a `Command` first, then the game acts on it
- Game rules without any printing, so a test can play it

**Run it**
```bash
cargo run --bin text_adventure
cargo test --bin text_adventure
```

Step-by-step explanation: [`src/Text_Adventure/Text_Adventure_README.md`](src/Text_Adventure/Text_Adventure_README.md)

## Part 20: Mini grep 🔎

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/mini_grep_demo.mp4

A command-line tool that finds lines in files, with `-i`, `-n`, `-v` and `-c`.

**Concepts covered**
- Command-line arguments with `env::args()`
- Reading line by line with `BufReader`
- `println!` vs `eprintln!`, and exit codes
- Writing code so that it can be tested

**Run it**
```bash
cargo run --bin mini_grep -- -in rust src/Mini_Grep/sample.txt
```

Step-by-step explanation: [`src/Mini_Grep/Mini_Grep_README.md`](src/Mini_Grep/Mini_Grep_README.md)

## Part 19: Unit Tests 🧪

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/unit_tests_demo.mp4

A date checker with 9 tests, plus new tests for the Temperature Converter, the Banking System and Number Stats.

**Concepts covered**
- `#[test]`, `assert!`, `assert_eq!`
- `#[cfg(test)]` and `use super::*`
- `#[should_panic]`, and tests that return a `Result`
- What is worth testing

**Run it**
```bash
cargo run --bin unit_tests
cargo test                      # all tests of all parts
```

Step-by-step explanation: [`src/Unit_Tests/Unit_Tests_README.md`](src/Unit_Tests/Unit_Tests_README.md)

## Part 18: Lifetimes Mini-Lab ⏳

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/lifetimes_lab_demo.mp4

Five small experiments with `'a`, the strangest-looking thing in Rust.

**Concepts covered**
- What `'a` really says, and what it doesn't do
- When Rust fills it in by itself
- Structs that hold a borrow
- `'static`

**Run it**
```bash
cargo run --bin lifetimes_lab
```

Step-by-step explanation: [`src/Lifetimes_Lab/Lifetimes_Lab_README.md`](src/Lifetimes_Lab/Lifetimes_Lab_README.md)

## Part 17: Generic "Largest" Finder 🧬

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/largest_finder_demo.mp4

One function that finds the largest item in any list: numbers, letters, words or your own types.

**Concepts covered**
- Generics `<T>`
- Trait bounds: `T: PartialOrd`
- Writing your own `trait` with a default method
- `&dyn Trait` for mixed lists

**Run it**
```bash
cargo run --bin largest_finder
```

Step-by-step explanation: [`src/Largest_Finder/Largest_Finder_README.md`](src/Largest_Finder/Largest_Finder_README.md)

## Part 16: Student Grades from a CSV 🎓

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/student_grades_demo.mp4

Reads a CSV file, reports broken rows, and prints a ranking and statistics per subject.

**Concepts covered**
- Iterator chains: `.map()`, `.filter()`, `.sum()`, `.collect()`
- Iterators are lazy
- Collecting into a `Result`: one bad cell stops the row

**Run it**
```bash
cargo run --bin student_grades
```

Step-by-step explanation: [`src/Student_Grades/Student_Grades_README.md`](src/Student_Grades/Student_Grades_README.md)

## Part 15: To-Do List (saved to a file) 💾

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/todo_file_demo.mp4

The same list, but it's still there after you quit.

**Concepts covered**
- Reading and writing with `std::fs`
- `?` on a `Result`
- Your own error type, and `impl From` so `?` can convert
- Exit codes

**Run it**
```bash
cargo run --bin todo_file
```

Step-by-step explanation: [`src/Todo_File/Todo_File_README.md`](src/Todo_File/Todo_File_README.md)

## Part 14: To-Do List (in memory) ✅

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/todo_list_demo.mp4

A to-do list split over three files that each have one job.

**Concepts covered**
- `mod`, `pub` and `use crate::`
- Private fields across files
- `.retain()`, `.get_mut()`, `.checked_sub()`

**Run it**
```bash
cargo run --bin todo_list
```

Step-by-step explanation: [`src/Todo_List/Todo_List_README.md`](src/Todo_List/Todo_List_README.md)

## Part 13: Traffic Light & Shapes 🚦

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/shapes_demo.mp4

A traffic light that knows what comes next, and shapes that each carry their own measurements.

**Concepts covered**
- `enum`: exactly one of a fixed list
- Enums that carry data
- `match` that must cover every option
- `Option` is just an enum

**Run it**
```bash
cargo run --bin shapes
```

Step-by-step explanation: [`src/Shapes/Shapes_README.md`](src/Shapes/Shapes_README.md)

## Part 12: Bank Account (Rusty Bank 2.0) 🏦

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/bank_account_demo.mp4

The bank from Part 4, rebuilt: each account protects its own money, every refusal says why, and money is stored in whole paise.

**Concepts covered**
- Private fields: rules nobody can skip
- `Result<(), BankError>` with your own error `enum`
- `impl Display` and `?`
- Why money shouldn't be an `f64`

**Run it**
```bash
cargo run --bin bank_account
```

Step-by-step explanation: [`src/Bank_Account/Bank_Account_README.md`](src/Bank_Account/Bank_Account_README.md)

## Part 11: Rectangle Calculator 📐

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/rectangle_calculator_demo.mp4

Type two rectangles: area, perimeter, and whether one fits inside the other.

**Concepts covered**
- `struct` and `impl`
- `&self` vs `&mut self`
- A constructor that gives back an `Option`, so a bad rectangle can't exist
- `#[derive(Debug, Clone, Copy, PartialEq)]`

**Run it**
```bash
cargo run --bin rectangle_calculator
```

Step-by-step explanation: [`src/Rectangle_Calculator/Rectangle_Calculator_README.md`](src/Rectangle_Calculator/Rectangle_Calculator_README.md)

## Part 10: Text Tools ✂️

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/text_tools_demo.mp4

Type a sentence and get its first and longest word, both kinds of reversal, a palindrome check and more. Works with accents and emoji.

**Concepts covered**
- Functions that give back a borrowed slice (`&str`)
- Bytes vs characters in UTF-8
- Building text with `.chars().rev().collect()`
- Changing a caller's text through `&mut String`

**Run it**
```bash
cargo run --bin text_tools
```

Step-by-step explanation: [`src/Text_Tools/Text_Tools_README.md`](src/Text_Tools/Text_Tools_README.md)

## Part 9: Ownership Playground 🔑

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/ownership_playground_demo.mp4

Seven small experiments with ownership, the idea that makes Rust different. The code has lines marked `ERROR:` that you can switch on to meet the compiler.

**Concepts covered**
- Move, copy and clone
- Lending with `&` instead of giving away
- Many readers **or** one writer
- Scope and `Drop`: seeing the moment a value is freed

**Run it**
```bash
cargo run --bin ownership_playground
```

Step-by-step explanation: [`src/Ownership_Playground/Ownership_Playground_README.md`](src/Ownership_Playground/Ownership_Playground_README.md)

## Part 8: Shopping List 🛒

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/shopping_list_demo.mp4

A shopping list you control with typed commands: `add milk`, `remove 2`, `remove milk`, `sort`, `show`.

**Concepts covered**
- Cutting a command in two with `.split_once()`
- `if let` and `while let`
- Finding an item with `.iter().position()`
- Matching two values at once with a tuple

**Run it**
```bash
cargo run --bin shopping_list
```

Step-by-step explanation: [`src/Shopping_List/Shopping_List_README.md`](src/Shopping_List/Shopping_List_README.md)

## Part 7: Word Counter 🔤

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/word_counter_demo.mp4

Paste some text and see how often each word appears, most used first. Then look up any word.

**Concepts covered**
- `HashMap`: Rust's `dict`
- `*counts.entry(word).or_insert(0) += 1`, the classic counting line
- `String` (owned) vs `&str` (borrowed view)
- Cleaning words with `.trim_matches()` and `.to_lowercase()`
- Sorting by two rules with `.then()`

**Run it**
```bash
cargo run --bin word_counter
```

Step-by-step explanation: [`src/Word_Counter/Word_Counter_README.md`](src/Word_Counter/Word_Counter_README.md)

## Part 6: Number Stats 📊

https://github.com/vatsalpatil/rust-learning-journey/raw/main/assets/number_stats_demo.mp4

A mini version of pandas' `describe()` in the terminal: type in numbers (or load sample temperatures) and see the count, mean, standard deviation, min, quartiles and max, plus a text histogram.

**Concepts covered**
- `Vec` in depth: `.push()`, `.remove()`, `.clear()`, `.extend_from_slice()`
- Slices `&[f64]`: letting a function look at a list without taking it
- `Option<f64>` for "an empty list has no average", with `?`, `match` and `let ... else`
- Sorting decimals with `.sort_by(|a, b| a.total_cmp(b))`, and why `.sort()` refuses
- Converting number types with `as`

**Run it**
```bash
cargo run --bin number_stats
```

Line-by-line explanation: [`src/Number_Stats/Number_Stats_README.md`](src/Number_Stats/Number_Stats_README.md)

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
