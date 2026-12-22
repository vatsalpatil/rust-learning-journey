# Part 20: Mini grep 🔎

A small version of `grep`, the famous tool that finds lines in files.

```bash
cargo run --bin mini_grep -- -in rust src/Mini_Grep/sample.txt
```
Everything after `--` goes to our program and not to cargo.

| Option | Does |
|---|---|
| `-i` | Ignore upper/lower case |
| `-n` | Show line numbers |
| `-v` | Show the lines that do **not** match |
| `-c` | Only count |

**Tests:** `cargo test --bin mini_grep` (5 tests)

**Learned:** command-line arguments, `BufReader`, `println!` vs `eprintln!`, exit codes, `Default`.

---

# 📖 The new ideas

## 1. Arguments

`env::args()` gives the words you typed after the program's name. The first one is the name itself, so we `.skip(1)`. Python: `sys.argv[1:]`.

`Config::parse` turns the words into a `struct`, or into an `Err` with an explanation. After that, the rest of the program never looks at raw text again.

## 2. ⭐ Code you can test

```rust
fn parse(args: impl Iterator<Item = String>) -> Result<Config, String>
```

`impl Iterator<Item = String>` means "anything that hands out Strings". The real program passes `env::args()`, the tests pass a simple list. If `parse` called `env::args()` by itself, you couldn't test it.

## 3. Line by line

```rust
let reader = BufReader::new(File::open(path)?);
for line in reader.lines() {
    let line = line?;
```

Part 15 read the whole file at once. That's fine for a to-do list, but not for a log file of 10 GB. `BufReader` only keeps a small piece in memory. Reading can fail at any moment, so every line is a `Result`.

## 4. ⭐ Two outputs

| | Goes to | For |
|---|---|---|
| `println!` | stdout | Results |
| `eprintln!` | stderr | Problems |

On the screen you see both. But with `mini_grep rust a.txt > found.txt`, only the results go into the file.

## 5. Exit codes

| Code | Meaning (same as the real grep) |
|---|---|
| 0 | Found something |
| 1 | Found nothing |
| 2 | Something went wrong |

One missing file doesn't stop the search. The others are still searched, and the exit code is 2.

---

## 🧯 A mistake, and the REAL compiler error

```rust
for line in reader.lines() {
    if line.contains("rust") { ... }
```
```text
error[E0599]: no method named `contains` found for enum `Result<T, E>`
6 |         if line.contains("rust") { println!("found"); }
  |                 ^^^^^^^^ method not found in `Result<String, std::io::Error>`
note: the method `contains` exists on the type `String`
```
**Fix:** `let line = line?;` first.

## 🏋️ Challenge

1. Colour the match red. (Hint: the colour codes from Part 5.)
2. Add `-l`: only show the names of files with a match.
3. Read from the keyboard when no file is given, so `type a.txt | mini_grep rust` works.

> 🔜 **Part 21:** the final project!
