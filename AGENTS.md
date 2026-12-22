# Project Memory: Rust Learning Journey

> Context file for any AI assistant (Claude, Copilot, ChatGPT, Cursor, ...). Read this first.

## Owner's goal
- Vatsal is **learning Rust from scratch, for fun and curiosity**. Background: Python / data analysis.
- Learning in public: each finished program becomes a numbered **LinkedIn and X post ("Learning Rust | Part N")** with a short demo video, linking to this GitHub repo.
- Priority is **understanding**, not production code. Keep programs small, beginner-friendly and heavily commented.

## How the project works
- One Cargo package (`Practice_1`, edition 2024). Each lesson is a separate binary declared in `Cargo.toml`:

  | Part | Binary | Source | Concepts |
  |------|--------|--------|----------|
  | 0 | `hello_world` | `src/Hello_World/Hello_World.rs` | `println!`, `fn main` |
  | 1 | `guessing_game` | `src/Guessing_Game/Guessing_Game.rs` | `mut`, stdin, `rand` crate, `parse` + `match` on `Result`, shadowing, `Ordering`, `loop`/`continue`/`break` |
  | 2 | `temperature_converter` | `src/Temperature_Converter/Temperature_Converter.rs` | own functions (params, return), reusing functions, `f64`, `if`/`else if`, `&&`/`||`, `matches!`, tuples, `unreachable!()`, `{:.2}` |
  | 3 | `loops_fizzbuzz` | `src/Loops_FizzBuzz/Loops_FizzBuzz.rs` | `for` + ranges (`..=` vs `..`), `while`, `%`, `.rev()`, `print!`, `-=`, `return` in a loop, `{:>4}` |
  | 4 | `banking_system` | `src/Banking_System/Banking_System.rs` | `const`, arrays `[T; N]`, `Vec<String>` + `push` + `format!`, `usize` indexes, `&mut balances[i]` + `*`, `bool` returns, `!`, `match` guards, `.iter().enumerate()`, `.chars().all()` closure, `if`/`else` as a value, `{:<8}` |
  | 5 | `chess_game` | `src/Chess_Game/` (`Chess_Game.rs` + `piece.rs`, `board.rs`, `moves.rs`, `ui.rs`) | modules (`mod`/`pub`/`use crate::`), `struct`, `enum` (with data), `impl` + `&self`/`&mut self`, `#[derive]` `Copy` vs `Clone`, `Option` (`if let`, `let else`, `matches!`), closures (`retain`/`filter`/`map`/`find`/`collect`), slices, ANSI colours, `#[test]` perft |
  | 6 | `number_stats` | `src/Number_Stats/Number_Stats.rs` | `Vec` methods, slices `&[f64]` vs `&mut Vec`, `for &n in`, `Option` + `?` + `let else`, `.to_vec()`, `.sort_by` + `total_cmp`, `as`, `.is_finite()` |
  | 7 | `word_counter` | `src/Word_Counter/Word_Counter.rs` | `HashMap`, `.entry().or_insert()`, `String` vs `&str`, `.trim_matches()`, `.sort_by().then()` |
  | 8 | `shopping_list` | `src/Shopping_List/Shopping_List.rs` | `.split_once()`, `.position()`, `if let`, `while let`, matching a tuple, `.remove()`, end of input |
  | 9 | `ownership_playground` | `src/Ownership_Playground/Ownership_Playground.rs` | ownership, move, `Copy` vs `.clone()`, `&` vs `&mut` rules, scope, `Drop` |
  | 10 | `text_tools` | `src/Text_Tools/Text_Tools.rs` | string slices, returning `&str`, bytes vs `.chars()`, `.collect()`, `&mut String` |
  | 11 | `rectangle_calculator` | `src/Rectangle_Calculator/Rectangle_Calculator.rs` | `struct`, `impl`, `&self`/`&mut self`, `Self`, constructor returning `Option`, `#[derive]`, slice patterns |
  | 12 | `bank_account` | `src/Bank_Account/Bank_Account.rs` | private fields, `Result` + own error `enum`, `impl Display`, `?`, `map_err`, `checked_add`, money as `u64` paise |
  | 13 | `shapes` | `src/Shapes/Shapes.rs` | `enum` with data, exhaustive `match`, `..` in patterns, `Option` as an enum |
  | 14 | `todo_list` | `src/Todo_List/Todo_List.rs` + `task.rs`, `list.rs` | modules in separate files, `pub` vs private, `.retain()`, `.get_mut()`, `.checked_sub()` |
  | 15 | `todo_file` | `src/Todo_File/Todo_File.rs` | `std::fs`, `?` on `Result`, own error type, `impl From`, `ExitCode`, `env::args` |
  | 16 | `student_grades` | `src/Student_Grades/Student_Grades.rs` | iterator chains, closures, laziness, collecting into `Result`, `.all()`, `.max_by()` |
  | 17 | `largest_finder` | `src/Largest_Finder/Largest_Finder.rs` | generics `<T>`, trait bounds, `where`, own `trait`, default methods, `&dyn Trait` |
  | 18 | `lifetimes_lab` | `src/Lifetimes_Lab/Lifetimes_Lab.rs` | lifetimes `'a`, elision, structs that borrow, `'static` |
  | 19 | `unit_tests` | `src/Unit_Tests/Unit_Tests.rs` | `#[test]`, `assert_eq!`, `#[cfg(test)]`, `#[should_panic]`, tests returning `Result` |
  | 20 | `mini_grep` | `src/Mini_Grep/Mini_Grep.rs` | command-line arguments, `BufReader`, `eprintln!`, exit codes, `Default`, `impl Iterator` parameter |
  | 21 | `text_adventure` | `src/Text_Adventure/Text_Adventure.rs` + `world.rs` | everything together: enums, structs, `HashMap`, modules, `Result`, tests that play the game |

- **Status:** the plan in `LEARNING_PLAN.md` (Parts 0-21) is complete.
- Run a lesson: `cargo run --bin <binary>`. Run all tests: `cargo test`.
- `src/main.rs` is the default Cargo stub, not a lesson.
- `assets/` holds the demo videos (`<lesson>_demo.mp4`) used in the README and the LinkedIn posts.
- Dependencies: `rand = "0.10"` (API: `rand::rng().random_range(a..=b)`, trait `rand::RngExt`).

## Adding a new part (the workflow)
1. Create `src/<Lesson_Name>/<Lesson_Name>.rs` plus `src/<Lesson_Name>/<Lesson_Name>_README.md`, and add a row to `src/src_README.md`. The `.rs` file gets a `//!` header listing the concepts, plus line comments explaining *why*.
2. Add a `[[bin]]` entry to `Cargo.toml` (snake_case name).
3. `cargo run --bin <name>` to check it works.
4. Record a demo video into `assets/` (terminal-style, real program output).
5. Add a "Part N" section to `README.md` and a row to the table above.
6. Commit and push to GitHub, so the link in the posts works.
7. Post on social media (see below).

## Rule: "post on social media"
When the owner finishes something and says **"post on social media"**, that is the go-ahead to publish on **both LinkedIn and X** without asking again:
1. Write both posts from what was built and learned (formats below), and attach the demo video from `assets/`.
2. Publish them through the connected browser (owner is signed in to linkedin.com and x.com). If a sign-in page appears, ask the owner to sign in, then continue.
3. Add a new section at the top of `SOCIAL_POSTS.md` with the date, what was built and learned, links, and the exact text of both posts. Commit and push.
4. Report the result and the post links.

Post formats:
- **LinkedIn:** a full post that tells what I built, what I learned, one takeaway, the GitHub link and a question to readers, plus hashtags. Remove LinkedIn's automatic link-preview card so the video can attach.
- **X:** max 280 chars (a link counts as 23, an emoji as 2). The hook, one or two lines on what I built or learned, the GitHub link, `#RustLang #LearningInPublic`. Same video.

**Every post must feel fresh, human-written and attractive:**
- Never reuse the previous post's structure, opening line or emoji pattern. Check `SOCIAL_POSTS.md` first and do something different.
- Rotate the angle: a story ("I got stuck on X for an hour..."), a surprise or "aha" moment, a before/after, a mistake I made, a mini-tutorial with a code snippet, a question to readers, a Python-vs-Rust comparison, a small win.
- Write like a real person in first person: casual, honest, a little personality. Short lines, varied rhythm. Mention a real detail from this part (a bug, a compiler error, something funny).
- Avoid AI-sounding phrasing: no "Excited to share", "Delighted to announce", "In today's fast-paced world", "game-changer", "dive into", "Let's embark". Use emojis to accent, not to decorate every line.
- Keep the series tag ("Learning Rust | Part N") somewhere, but its position and wording can change.
- The demo video's look can change too (colours, layout, title card), as long as it shows the real program running.

`SOCIAL_POSTS.md` is the single log of every post. Don't create separate per-post files.

## Rule: every folder has its own README, named after the folder
- **Every folder must contain its own README** that explains what is in it (build output like `target/` excepted).
- **Naming:** the project root keeps plain `README.md` (GitHub shows it on the repo page). Every subfolder names it `<FolderName>_README.md`, e.g. `src/Guessing_Game/Guessing_Game_README.md`, `src/src_README.md`, `assets/assets_README.md`.
- Lesson folders: what the program does, how to run it, how it works step by step, and what was learned.
- Other folders (`src/`, `assets/`, ...): what the folder holds, with a table of its contents.
- When you add, rename or change a folder or file, update that folder's README (and `src/src_README.md` for a new lesson) in the same change.

## Conventions for AI helpers
- Explain new Rust concepts simply; compare to Python where it helps.
- Don't add complex abstractions, frameworks or extra crates unless the lesson is about them.
- Never commit build output (`target/`, `*.exe`, `*.pdb`).
- Ask before pushing to GitHub or posting publicly, except when the owner says "post on social media" (that covers the push and both posts).

## Links
- GitHub: https://github.com/vatsalpatil/rust-learning-journey
- X: https://x.com/VatsalPatil1308
- Post log: `SOCIAL_POSTS.md`
