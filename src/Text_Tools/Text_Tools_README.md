# Part 10: Text Tools ✂️

Type a sentence and get its first word, longest word, both kinds of reversal, a palindrome check and a capitalised version.

**Run:** `cargo run --bin text_tools`

Try `never odd or even`, and something with accents, such as `café straße über`.

**Learned:** text slices, functions that give back a borrow, bytes vs characters, building new text, `&mut String`.

---

# 📖 The new ideas

## 1. ⭐ Giving back a slice

```rust
fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(end) => &text[..end],
        None => text,
    }
}
```

No text is copied. The result is a **window** into the text you passed in:

```text
 text:    n e v e r   o d d   o r   e v e n
          └───────┘
          result = &text[..5]
```

| Slice | Means |
|---|---|
| `&text[..5]` | From the start, up to but not including 5 |
| `&text[6..9]` | From 6, up to but not including 9 |
| `&text[6..]` | From 6 to the end |

While that window exists, Rust won't let you change `text`. Otherwise the window would show something that's gone.

## 2. `&str` or `String` as a result?

| Function | Gives back | Why |
|---|---|---|
| `first_word`, `longest_word` | `&str` | The answer is already inside the text |
| `reverse_words`, `reverse_letters` | `String` | The answer is new text, so somebody must own it |
| `capitalise` | nothing | It changes your `String` directly, through `&mut` |

## 3. Bytes are not characters

Rust stores text as UTF-8, where a character takes 1 to 4 bytes:

| Text | `.len()` (bytes) | `.chars().count()` |
|---|---|---|
| `cafe` | 4 | 4 |
| `café` | 5 | 4 |
| `🦀` | 4 | 1 |

So `text[0]` doesn't exist: would that be a byte or a character? Rust makes you choose. And a slice that cuts through the middle of a character **crashes** the program. `.find()` always gives a safe position.

## 4. Building text from characters

```rust
text.chars().rev().collect()
```

Walk through the characters, backwards, and collect them into a `String`. Rust knows it should be a `String` from the function's return type.

## 5. One letter can become two

`'ß'.to_uppercase()` is `SS`. So `.to_uppercase()` gives a small sequence instead of one `char`, and we add it with `.extend()`.

---

## 🧯 A mistake, and the REAL compiler error

```rust
println!("{}", text[0]);
```
```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
   |                         ^ string indices are ranges of `usize`
   = note: you can use `.chars().nth()` or `.bytes().nth()`
```
**Fix:** `text.chars().next()` for the first character. It gives an `Option`, because the text could be empty.

## 🏋️ Challenge

1. Write `last_word(text: &str) -> &str`. (Hint: `.rfind(' ')`.)
2. Count the vowels.
3. Write `is_anagram(a, b)`: do two words have the same letters? (Hint: collect the letters into a `Vec` and sort it.)
4. 🤔 Print `&"café"[..4]`. What happens?

> 🔜 **Part 11:** your own types, with `struct`.
