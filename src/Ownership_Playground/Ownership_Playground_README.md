# Part 9: Ownership Playground 🔑

Seven small experiments with the idea that makes Rust different from every other popular language. There's nothing to type: run it and read the output next to the code.

**Run:** `cargo run --bin ownership_playground`

**Learned:** move, copy, clone, borrowing with `&` and `&mut`, scope, and `Drop`.

---

# 📖 The idea

## The three rules

1. Every value has exactly **one owner** (a variable).
2. Giving it away **moves** it. The old owner can't use it anymore.
3. When the owner goes **out of scope** (at its `}`), the value is freed.

**Why?** Every program has to give memory back at some point:

| | Who cleans up? | Price |
|---|---|---|
| C | You, by hand | Forget it or do it twice, and you get bugs and security holes |
| Python | A garbage collector, while running | Slower, more memory |
| Rust | The compiler works it out before the program runs | You must follow the three rules |

## Experiment 1: move

```rust
let a = String::from("pizza");
let b = a;
```

```text
 before:  a ──► "pizza"          after:  a ✗
                                         b ──► "pizza"
```

The text isn't copied. Only the ownership changes hands. In Python, `a` and `b` would now both point to the same text.

## Experiment 2 and 3: copy and clone

| | Happens | For |
|---|---|---|
| **Copy** | By itself | Small simple values: numbers, `bool`, `char` |
| **Clone** | Only if you write `.clone()` | Anything bigger, like `String` and `Vec` |

A copy that costs work is always visible in the code. The program also prints whether both texts are at the same place in memory: they aren't.

## Experiment 4 and 5: functions

| Parameter | Call | Afterwards |
|---|---|---|
| `food: String` | `eat(c)` | `c` is gone, the function owned it |
| `food: &str` | `look(&b)` | `b` is still yours |

This is why almost every function in the earlier parts takes `&`.

## Experiment 6: ⭐ many readers OR one writer

- as many `&` borrows as you like, **or**
- exactly one `&mut` borrow,
- never both at the same time.

Compare a shared document: many people can read it, but if somebody rewrites it while you're reading, you get nonsense. Rust checks this before your program runs.

A borrow ends at its **last use**, not at the `}`. That's why the writer is allowed as soon as the readers are done.

## Experiment 7: scope

`Noisy` has a `drop` method that prints a message, so you can **see** when values are freed: at the closing brace of the block they were created in, or earlier if you call `drop(value)`.

---

## 🧯 Two mistakes, and the REAL compiler errors

**Using a moved value**
```text
error[E0382]: borrow of moved value: `a`
51 |     let a = String::from("pizza");
   |         - move occurs because `a` has type `String`, which does not implement the `Copy` trait
52 |     let b = a;
   |             - value moved here
54 |     println!("{a}");
   |                ^ value borrowed here after move
```

**A reader and a writer together**
```text
error[E0502]: cannot borrow `dinner` as mutable because it is also borrowed as immutable
80 |     let reader1 = &dinner;
   |                   ------- immutable borrow occurs here
84 |     let writer = &mut dinner;
   |                  ^^^^^^^^^^^ mutable borrow occurs here
86 |     println!("{reader1}");
   |                ------- immutable borrow later used here
```
Read these like a story: where it started, where it went wrong, where it mattered.

## 🏋️ Challenge

1. Remove the `//` in front of each `ERROR:` line, one at a time (also remove the word `ERROR:`). Guess the message first.
2. Change `eat` so that it gives the food **back** (`-> String`). Can `main` use it again?
3. 🤔 What happens if you call `drop(early)` twice?

> 🔜 **Part 10:** Text Tools, borrowing pieces of text.
