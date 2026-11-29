# Part 1: Guessing Game 🎯

The computer picks a secret number from 1 to 100. You keep guessing, and it says whether you're too small or too big, until you get it.

**Run:** `cargo run --bin guessing_game`

**Demo:** [`../../assets/guessing_game_demo.mp4`](../../assets/guessing_game_demo.mp4)

**How it works**
1. `rand::rng().random_range(1..=100)` picks the secret number.
2. `loop` keeps asking for input with `io::stdin().read_line(&mut guess)`.
3. `guess.trim().parse()` turns the text into a `u32`. A `match` on `Ok` / `Err` skips bad input with `continue`.
4. `guess.cmp(&secret_number)` returns `Ordering::Less / Greater / Equal`. On `Equal` the player wins and `break` ends the loop.

**Learned:** `mut`, mutable references, external crates, `Result` + `match`, shadowing, the `Ordering` enum, `loop`/`continue`/`break`.
