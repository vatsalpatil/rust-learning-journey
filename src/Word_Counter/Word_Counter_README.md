# Part 7: Word Counter 🔤

Type or paste some text, finish with an empty line, and see how often each word appears. Then look up any word.

**Run:** `cargo run --bin word_counter`

**How it works**
1. `read_text` collects lines into one `String` until it gets an empty line.
2. `count_words` splits the text, cleans each word, and counts it in a `HashMap`.
3. `sorted_counts` copies the pairs into a `Vec` and sorts them, because a `HashMap` has no order.
4. `counts.get(&query)` looks up one word.

**Learned:** `HashMap`, `.entry().or_insert()`, `String` vs `&str`, cleaning text, sorting by two rules.

---

# 📖 The new ideas

## 1. `HashMap`, Rust's `dict`

A `Vec` finds things by position. A `HashMap` finds things by **key**: here the key is a word and the value is its count.

| Rust | Python |
|---|---|
| `use std::collections::HashMap;` | built in |
| `HashMap::new()` | `{}` |
| `map.insert(k, v)` | `d[k] = v` |
| `map.get(&k)` | `d.get(k)` |
| `map.len()` | `len(d)` |
| `for (k, v) in &map` | `for k, v in d.items()` |

`HashMap<String, u32>` says: every key is a `String`, every value a `u32`. You can't mix types.

## 2. ⭐ The counting line

```rust
*counts.entry(word).or_insert(0) += 1;
```

| Piece | Meaning |
|---|---|
| `counts.entry(word)` | "The place in the map for this word", used or still empty |
| `.or_insert(0)` | If it's empty, put `0` there. Either way, give back a `&mut` to the number |
| `*` | Follow that borrow to the number itself (Part 4) |
| `+= 1` | Add one |

Python: `counts[word] = counts.get(word, 0) + 1`. Python looks the word up twice, `entry` does it once.

## 3. `String` vs `&str`

| | `String` | `&str` |
|---|---|---|
| What | Text you **own** | A borrowed **view** of text |
| Can grow? | Yes, `.push_str()` | No |
| Use it for | Storing text | Looking at text |

In this program:
- `count_words(text: &str)` only reads the text, so it borrows.
- The map's keys are `String`, because the map must **own** its words.
- `sorted_counts` gives back `&str` views into those keys, so no text is copied.

## 4. Cleaning a word

```rust
raw.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
```

`trim_matches` cuts matching characters from both **ends** only. So `"Hello,"` becomes `Hello`, but `don't` keeps its apostrophe.

## 5. Sorting by two rules

```rust
pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
```

- `b.1.cmp(&a.1)`: compare the counts, `b` first, so the biggest comes first.
- `.then(...)`: only if the counts are equal, compare the words from A to Z.

Without the second rule, equal words would appear in a different order each time you run it, because a `HashMap` shuffles its contents.

---

## 🧯 A mistake, and the REAL compiler error

```rust
counts[&word] += 1;
```
```text
error[E0594]: cannot assign to data in an index of `HashMap<String, u32>`
```
You may **read** with `counts[&word]` (it crashes if the word is missing), but not change. **Fix:** use `.entry()`, which also handles new words.

## 🏋️ Challenge

1. Skip common words like "the", "and", "a". (Hint: an array and `.contains()`.)
2. Show the longest word too.
3. Count **letters** instead of words: `HashMap<char, u32>`.
4. 🤔 Remove the `.then(...)` and run it a few times on `b a c`. What changes?

> 🔜 **Part 8:** a Shopping List with typed commands.
