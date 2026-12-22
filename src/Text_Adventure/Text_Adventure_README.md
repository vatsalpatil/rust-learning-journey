# Part 21: The Dark Lighthouse 🗼 (final project)

A storm is coming, a ship is close to the rocks, and the lighthouse is dark. You have 20 turns to light it.

**Run:** `cargo run --bin text_adventure`
**Tests:** `cargo test --bin text_adventure` (6 tests, one of them plays the whole game)

| You type | |
|---|---|
| `go north` or just `n` | Walk |
| `take lamp`, `use lamp` | Items |
| `look`, `inventory`, `help` | Free, they cost no turn |

<details>
<summary>🗺️ Map (spoiler)</summary>

```text
              Forest ── Hut
                │
 Lighthouse ─ Beach ── Cave (dark!)
```
</details>

---

## 🧩 Everything comes together

| Idea | From | Here |
|---|---|---|
| `match`, input, loops | Parts 1–3 | Everywhere |
| `Vec`, `HashMap` | Parts 6–8 | Your bag, and what lies in each room |
| Borrowing | Parts 9–10 | `&self` looks, `&mut self` plays |
| `struct` + methods | Parts 11–12 | `Game` |
| `enum` | Part 13 | `Room`, `Item`, `Direction`, `Command`, `State` |
| Modules | Part 14 | `world.rs` has the rules, `Text_Adventure.rs` the screen |
| `Result` | Parts 12, 15 | Commands we don't understand |
| Iterators, closures | Part 16 | Finding items, building text |
| `#[derive(Hash)]` | Part 17 | A `Room` as a key in the `HashMap` |
| Tests | Part 19 | A robot plays the game |

# 📖 Three ideas behind the design

## 1. ⭐ Text first becomes a `Command`

```text
"Take THE lamp" ──parse──► Command::Take(Item::Lamp) ──act──► "You take the lamp."
```

`parse` only knows about words. `act` only knows about the game. The game never has to deal with typing mistakes, because a wrong command can't become a `Command`.

## 2. ⭐ The rules never print

`act` **gives back** its text, and `main` prints it. That's what makes this test possible:

```rust
const SOLUTION: &str = "n, take oil, e, take lamp, use lamp, w, s, e, take key, w, w, use key";

#[test]
fn the_game_can_be_won() {
    assert_eq!(play(SOLUTION).state(), State::Won);
}
```

If a change to the map ever makes the game impossible, this test fails right away.

## 3. The map is a `match`

```rust
(Room::Beach, North) => Some(Room::Forest),
...
_ => None,
```

A room and a direction together give the next room, or `None`.

---

## 🧯 A mistake, and the REAL compiler error

Use an enum as a `HashMap` key without `Hash`:
```text
error[E0277]: the trait bound `Room: Hash` is not satisfied
4 |     m.insert(Room::Beach, 1);
  |       ^^^^^^ ----------- `Room` doesn't satisfy the trait bound
```
**Fix:** `#[derive(PartialEq, Eq, Hash)]`.

## 🏋️ Challenge

1. Add a room and an item. The compiler shows you which `match`es to update.
2. Add `drop <item>`.
3. Save the game to a file (Part 15).
4. Write your own story with the same engine.

---

## 🎓 That was the whole plan

From `Hello, World!` to a tested game in 21 parts. Where to go next:
- **[The Rust Book](https://doc.rust-lang.org/book/)**, from chapter 13 on: closures, smart pointers, threads
- **[Rustlings](https://github.com/rust-lang/rustlings)**: small exercises that you fix until they compile
- **Data analysis in Rust:** [Polars](https://pola.rs), a fast DataFrame library written in Rust that you can also use from Python
