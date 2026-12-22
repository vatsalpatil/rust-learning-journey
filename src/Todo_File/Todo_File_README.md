# Part 15: To-Do List (saved to a file) 💾

The to-do list again, but now it's still there after you quit.

**Run:** `cargo run --bin todo_file`
**Your own file:** `cargo run --bin todo_file -- work.txt`

The list is a normal text file, so you can also open it in an editor:
```text
[ ] buy milk
[x] learn Rust
```

**Learned:** reading and writing files, `?` with `Result`, your own error type, `From`, exit codes.

---

# 📖 The new ideas

## 1. Files

| Rust | Python |
|---|---|
| `fs::read_to_string(path)` | `open(path).read()` |
| `fs::write(path, text)` | `open(path, "w").write(text)` |

Both give a `Result`, because with files a lot can go wrong: missing, locked, no permission, disk full.

## 2. ⭐ `?`: pass the problem up

```rust
let mut tasks = load(path)?;
```

is short for:

```rust
let mut tasks = match load(path) {
    Ok(tasks) => tasks,
    Err(error) => return Err(error.into()),
};
```

Every `?` in `run` leads to **one** place, `main`, which prints the error. The normal steps stay easy to read. It's a bit like Python's exceptions, except you can **see** which lines may fail.

## 3. Your own error type

```rust
enum TodoError {
    File(io::Error),
    BadLine { number: usize, text: String },
}
```

Two different kinds of trouble in one type. `Display` writes the message for each of them.

## 4. `From`: conversion for `?`

```rust
impl From<io::Error> for TodoError { ... }
```

`fs::write` gives an `io::Error`, but `save` promises a `TodoError`. With this `From`, the `?` converts it by itself.

## 5. ⭐ Which errors are normal?

| Problem | What the program does | Why |
|---|---|---|
| File doesn't exist | Starts with an empty list | Normal on the first run |
| No permission | Stops with a message | We can't do our job |
| A line it doesn't understand | Stops with the line number | If it skipped the line, the next save would **erase** it |

The last one is easy to get wrong. When in doubt, don't destroy the user's data.

## 6. Exit codes

`main` gives back `ExitCode::SUCCESS` or `ExitCode::FAILURE`. You don't see it, but other programs and scripts use it to know whether things went well.

---

## 🧯 A mistake, and the REAL compiler error

Leave out the `impl From<io::Error>`:
```text
error[E0277]: the trait bound `TodoError: From<std::io::Error>` is not satisfied
51 |         Err(error) => return Err(error.into()),
   |                                        ^^^^ unsatisfied trait bound
```
Rust doesn't know how to turn one error into the other.

## 🏋️ Challenge

1. Add `clean` from Part 14.
2. Save the date with each task.
3. Safer saving: write to `todo.tmp` first, then `fs::rename` it. What could go wrong without this?

> 🔜 **Part 16:** reading a CSV file with iterators.
