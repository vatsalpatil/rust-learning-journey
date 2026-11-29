# Project Memory: Rust Learning Journey

> Context file for any AI assistant (Claude, Copilot, ChatGPT, Cursor, ...). Read this first.

## Owner's goal
- Vatsal is **learning Rust from scratch, for fun and curiosity**. Background: Python / data analysis.
- Learning in public: each finished program becomes a numbered **LinkedIn post ("Learning Rust | Part N")** with a short demo video, linking to this GitHub repo.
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
1. Create `src/<Lesson_Name>/<Lesson_Name>.rs` plus `src/<Lesson_Name>/README.md`, and add a row to `src/README.md`. The `.rs` file gets a `//!` header listing the concepts, plus line comments explaining *why*.
2. Add a `[[bin]]` entry to `Cargo.toml` (snake_case name).
3. `cargo run --bin <name>` to check it works.
4. Record a demo video into `assets/` (terminal-style, real program output).
5. Add a "Part N" section to `README.md` and a row to the table above.
6. Draft the LinkedIn post: hook line, what I built, ✅ what I learned, 💡 takeaway, GitHub link, ask readers for ideas, hashtags. Always get the owner's approval before posting.

## Rule: every folder has its own README.md
- **Every folder in the project must contain a `README.md`** that explains what is in it (build output like `target/` excepted).
- Lesson folders: what the program does, how to run it, how it works step by step, and what was learned.
- Other folders (`src/`, `assets/`, ...): what the folder holds, with a table of its contents.
- When you add, rename or change a folder or file, update that folder's `README.md` (and `src/README.md` for a new lesson) in the same change.

## Rule: memory files in subfolder projects carry the project name
- A project in a subfolder keeps its AI memory in `<ProjectName>_AGENTS.md` (here: `Practice_1_AGENTS.md`).
- Next to it, keep a short `AGENTS.md` and a `CLAUDE.md` (`@<ProjectName>_AGENTS.md`) that point to it, because AI tools only auto-load those exact names.
- The workspace root (`RustPractisePrograms/`) has its own `AGENTS.md` / `CLAUDE.md` that point to each project's named memory file. A new project folder (e.g. `Practice_2`) gets the same setup and a line in the root files.

## Conventions for AI helpers
- Explain new Rust concepts simply; compare to Python where it helps.
- Don't add complex abstractions, frameworks or extra crates unless the lesson is about them.
- Never commit build output (`target/`, `*.exe`, `*.pdb`).
- Ask before pushing to GitHub or posting anything publicly.

## Links
- GitHub: https://github.com/vatsalpatil/rust-learning-journey
