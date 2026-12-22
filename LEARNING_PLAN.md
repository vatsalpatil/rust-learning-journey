# 🗺️ Rust Learning Plan

One small program per part. Each part teaches a few new ideas and reuses the old ones, so you build up step by step.

**How we do each part (same as the Guessing Game):**
1. I explain the new ideas in simple words first (with Python comparisons).
2. We write the program together, a few lines at a time.
3. You run it with `cargo run --bin <name>` and play with it.
4. I add a line-by-line explanation to that part's README.
5. You try the small **challenge**, by yourself first.
6. Commit, push, and post (if you want).

🎓 **All 21 parts are done.** The challenges at the end of each part's README are still there to try.

---

## Stage 1: The basics (how Rust code looks)

| ✅ | Part | Program | What you'll learn |
|---|---|---|---|
| ✅ | 0 | Hello World | `fn main`, `println!` |
| ✅ | 1 | Guessing Game | `let`/`mut`, input, `parse`, `match`, `Result`, `loop` |
| ✅ | 2 | Temperature Converter (°C ↔ °F) | Number types (`i32`, `f64`), maths, `if / else`, writing your own **functions** with inputs and return values |
| ✅ | 3 | Multiplication Table & FizzBuzz | `for` loops, ranges (`1..=10`), `while`, the `%` operator |
| ✅ | 4 | Simple Banking System (PIN + change PIN, 3 accounts, deposit, withdraw, transfer, history, daily limit, minimum balance) | `const`, arrays, a first look at `Vec` and `format!`, `&mut` parameters and `*`, functions returning `bool`, `match` guards |

**Challenge for Stage 1:** add a "play again? (y/n)" question to the Guessing Game, and count how many guesses it took.

## ⭐ Bonus jump: Part 5

| ✅ | Part | Program | What you'll learn |
|---|---|---|---|
| ✅ | 5 | Rust Chess (two players, every rule, coloured terminal UI) | A preview of Stages 4 and 5: `struct`, `enum`, `impl`, `Option`, `#[derive]`, closures, modules across 5 files, `#[test]`. The parts below go back and study each idea slowly. |

> Chess took number 5, so every later part moved up by one. (Older posts call the bank upgrade "Part 11"; it's now Part 12.)

## Stage 2: Collections (storing many values)

| ✅ | Part | Program | What you'll learn |
|---|---|---|---|
| ✅ | 6 | Number Stats (a mini pandas `describe()` + histogram) | `Vec` methods, slices `&[f64]`, `Option` with `?`, sorting decimals, `as` |
| ✅ | 7 | Word Counter | `String` vs `&str`, `.split_whitespace()`, `HashMap` |
| ✅ | 8 | Shopping List (add / remove / show) | A menu loop, `Vec<String>`, `.remove()`, indexes |

## Stage 3: Ownership ⭐ (the most important Rust idea)

| ✅ | Part | Program | What you'll learn |
|---|---|---|---|
| ✅ | 9 | Ownership Playground (small experiments) | **Ownership** (who owns a value), **move**, `.clone()`, and reading compiler errors on purpose |
| ✅ | 10 | Text Tools (longest word, reverse words) | **Borrowing**: `&` and `&mut`, slices (`&s[0..3]`), why Rust allows only one changer at a time |

> This is the part that makes Rust different from Python. We'll go extra slow here.

## Stage 4: Building your own types

| ✅ | Part | Program | What you'll learn |
|---|---|---|---|
| ✅ | 11 | Rectangle Calculator | `struct`, `impl`, methods (`&self`), `#[derive(Debug)]` |
| ✅ | 12 | Bank Account (upgrade of Part 4) | `struct` + methods that change data (`&mut self`), returning `Result` for errors like "not enough money" |
| ✅ | 13 | Traffic Light / Shapes | `enum` with data, `match` on enums, `Option` (`Some` / `None`) |

## Stage 5: Organising and handling errors properly

| ✅ | Part | Program | What you'll learn |
|---|---|---|---|
| ✅ | 14 | To-Do List (in memory) | Modules (`mod`), splitting code into files, `pub` |
| ✅ | 15 | To-Do List (saved to a file) | Reading/writing files (`std::fs`), the `?` operator, your own error type |
| ✅ | 16 | Student Grades from a CSV file | Iterators: `.map()`, `.filter()`, `.sum()`, closures (`|x| x * 2`) |

## Stage 6: Going further

| ✅ | Part | Program | What you'll learn |
|---|---|---|---|
| ✅ | 17 | Generic "Largest" finder | Generics (`<T>`), traits (`trait`, `impl Trait for`) |
| ✅ | 18 | Lifetimes Mini-Lab | **Lifetimes** (`'a`): why Rust sometimes asks "how long does this borrow live?" |
| ✅ | 19 | Unit Tests for earlier programs | `#[test]`, `assert_eq!`, `cargo test` |
| ✅ | 20 | Command-line Tool (mini `grep`) | Command-line arguments, putting everything together |
| ✅ | 21 | Final project: Text Adventure Game | Everything above, in one fun program |

---

## Tips

- **Read the compiler errors.** Rust's errors are very helpful. They often tell you the exact fix.
- **Don't rush Stage 3.** Ownership and borrowing are the heart of Rust. Everything after depends on them.
- **Type the code yourself**, don't copy-paste. Your fingers learn the syntax.
- Free book to read alongside: [The Rust Programming Language](https://doc.rust-lang.org/book/) ("the Book"). This plan follows the same order.
