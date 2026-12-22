# Part 8: Shopping List 🛒

A shopping list you control with typed commands, such as `add brown bread` or `remove 2`.

**Run:** `cargo run --bin shopping_list`

| Command | What it does |
|---|---|
| `add milk` | Adds an item (refuses doubles, also `Milk`) |
| `remove 2` / `remove milk` | Removes by number or by name |
| `show`, `sort`, `clear`, `quit` | What they say |

**Learned:** splitting commands, searching a list, `if let`, `while let`, matching two values at once, noticing the end of the input.

---

# 📖 The new ideas

## 1. Cutting a command in two

```rust
let (command, rest) = line.split_once(' ').unwrap_or((line.as_str(), ""));
```

| Input | `split_once(' ')` | Result |
|---|---|---|
| `add brown bread` | `Some(("add", "brown bread"))` | command `add`, rest `brown bread` |
| `show` | `None` (no space) | command `show`, rest empty |

`unwrap_or(x)` means "the value inside, or `x` if there is none".

## 2. ⭐ `if let` and `while let`

When you only care about the `Some` case, a full `match` is too much writing:

```rust
if let Some(i) = find(&items, rest) {
    // runs only if something was found, and `i` is the index
}
```

`while let` does the same in a loop: "keep going as long as there is a value".

```rust
while let Some(line) = read_line() { ... }
```

`read_line` gives `None` when the input has ended (Ctrl+Z then Enter on Windows). In the earlier programs, that would have repeated the menu forever.

## 3. Searching

```rust
items.iter().position(|item| item.to_lowercase() == name.to_lowercase())
```

`.position(test)` gives `Some(index)` of the first item that passes the test, or `None`. Python: a loop with `enumerate`, or `list.index()`, which crashes if nothing is found.

## 4. Matching two things at once

```rust
match (command, rest.is_empty()) {
    ("add", false) => { ... }             // "add milk"
    ("add" | "remove", true) => { ... }   // "add" and nothing else
    ("show", _) => show(&items),
```

We put two values in a tuple and match both. `|` means "or", and `_` means "I don't care".

## 5. `.remove()` gives you the item

```rust
let removed = items.remove(i);
```

The item isn't thrown away. It **moves** out of the list to you, and all later items shift one place to the left. That movement is the subject of Part 9.

---

## 🧯 A mistake, and the REAL compiler error

```rust
items.push(rest);
```
```text
error[E0308]: mismatched types
68 |                     items.push(rest);
   |                           ---- ^^^^ expected `String`, found `&str`
```
`rest` is only a view of the line you typed. That line is gone in the next round, but the list must keep its items. **Fix:** `rest.to_string()` makes a copy the list can own.

## 🏋️ Challenge

1. Add `move 3 1`: move item 3 to the top. (Hint: `.remove()` and `.insert()`.)
2. Add amounts: `add 2 milk`.
3. Add `undo` for the last removed item. (Hint: keep it in an `Option<String>`.)

> 🔜 **Part 9:** Ownership, the idea that makes Rust different.
