# 🦀 Rust Learning Journey

Rust programs I write while learning the language, for fun and out of curiosity. Each part is a small, runnable program with comments that explain what I learned.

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
