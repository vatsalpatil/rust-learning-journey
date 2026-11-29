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

- Run a lesson: `cargo run --bin <binary>`
- `src/main.rs` is the default Cargo stub, not a lesson.
- `assets/` holds the demo videos (`<lesson>_demo.mp4`) used in the README and the LinkedIn posts.
- Dependencies: `rand = "0.10"` (API: `rand::rng().random_range(a..=b)`, trait `rand::RngExt`).

## Adding a new part (the workflow)
1. Create `src/<Lesson_Name>/<Lesson_Name>.rs` plus `src/<Lesson_Name>/<Lesson_Name>_README.md`, and add a row to `src/src_README.md`. The `.rs` file gets a `//!` header listing the concepts, plus line comments explaining *why*.
2. Add a `[[bin]]` entry to `Cargo.toml` (snake_case name).
3. `cargo run --bin <name>` to check it works.
4. Record a demo video into `assets/` (terminal-style, real program output).
5. Add a "Part N" section to `README.md` and a row to the table above.
6. Draft the LinkedIn post: hook line, what I built, ✅ what I learned, 💡 takeaway, GitHub link, ask readers for ideas, hashtags. Always get the owner's approval before posting.
7. Draft the X post (max 280 chars, a link counts as 23, an emoji as 2): "🦀 Learning Rust | Part N: <name>", one line on what I built, a short "Learned:" list, GitHub link, `#RustLang #LearningInPublic`. Attach the same demo video. Get approval before posting.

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
- Ask before pushing to GitHub or posting anything publicly.

## Links
- GitHub: https://github.com/vatsalpatil/rust-learning-journey
- X: https://x.com/VatsalPatil1308
- Posted so far: Part 1 on LinkedIn and X (2026-11-29)
