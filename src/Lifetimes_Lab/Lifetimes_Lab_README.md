# Part 18: Lifetimes Mini-Lab ⏳

Five small experiments with `'a`, the strangest-looking thing in Rust. There's nothing to type, just run it.

**Run:** `cargo run --bin lifetimes_lab`

**Learned:** what `'a` means, when you need it, structs that borrow, `'static`.

---

# 📖 The idea

## The problem it solves

A borrow is an arrow to a value that belongs to someone else. What if that value is freed while the arrow still exists? In C you'd read garbage, and that's one of the most common causes of security holes. Rust checks that **no arrow outlives its value**.

## ⭐ `'a` only describes, it changes nothing

```rust
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str
```

Read it as: "the result points into `x` or `y`, so only use it while **both** are still there."

| Piece | Meaning |
|---|---|
| `<'a>` | "I'm going to talk about a lifetime, let's call it `'a`" |
| `x: &'a str` | This borrow is connected to `'a` |
| `-> &'a str` | ...and so is the result |

It doesn't keep anything alive longer. It's a label that tells the compiler what belongs together.

## Experiment 1: usually you write nothing

With one borrow in and one borrow out, the result can only come from that one. Rust fills it in ("elision"). That's why Parts 1 to 17 never needed `'a` in a function.

## Experiment 2: two inputs

Now the result could come from `x` or from `y`, so Rust asks you.

## Experiment 3: connect only what's connected

```rust
fn without_prefix<'a>(text: &'a str, prefix: &str) -> &'a str
```

The result always comes from `text`. By **not** writing `'a` at `prefix`, we say that the prefix may disappear. The program shows it: `prefix` is freed, and `host` still works.

## Experiment 4: a struct that borrows

```rust
struct Highlight<'a> {
    text: &'a str,
    line: usize,
}
```

"A `Highlight` can't outlive the text it points to." If you'd rather not think about that, store a `String`: it costs a copy, but then the struct owns its text. For beginners that's often the better choice.

## Experiment 5: `'static`

Text in quotes is stored inside the program itself, so it lives as long as the program runs. That's `&'static str`.

---

## 🧯 Two mistakes, and the REAL compiler errors

**Leaving out `'a`**
```text
error[E0106]: missing lifetime specifier
22 | fn longer(x: &str, y: &str) -> &str {
   |              ----     ----     ^ expected named lifetime parameter
   = help: this function's return type contains a borrowed value, but the signature
           does not say whether it is borrowed from `x` or `y`
```

**An arrow that outlives its value**
```text
error[E0597]: `inner` does not live long enough
64 |     { let inner = String::from("a much, much longer text"); result = longer(&outer, &inner); }
   |                                                                       borrowed value ^^^^^^   - `inner` dropped here while still borrowed
65 |     println!("{result}");
   |                ------ borrow later used here
```
*(second message shortened a little)*

This is the bug that `'a` is for, caught before the program ever ran.

## 🏋️ Challenge

1. Try both `ERROR:` experiments in the code.
2. Write `first_line(text: &str) -> &str`. Do you need `'a`?
3. Change `Highlight` so that it owns its text. Which `'a`s can you delete?

> 🔜 **Part 19:** tests.
