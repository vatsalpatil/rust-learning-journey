# Part 16: Student Grades from a CSV file 🎓

Reads a CSV file, reports broken rows, and prints a ranking and statistics for each subject. This is what you'd normally do with pandas.

**Run:** `cargo run --bin student_grades`
**Your own file:** `cargo run --bin student_grades -- my_grades.csv`

`grades.csv` has two broken rows on purpose: an empty grade and the text `abc`.

**Learned:** iterator chains, laziness, collecting into a `Result`, `max_by`, `all`.

---

# 📖 The new ideas

## 1. ⭐ Iterator chains

```rust
let stars: Vec<&str> = students
    .iter()
    .filter(|s| s.average() >= 85.0)
    .map(|s| s.name.as_str())
    .collect();
```

Read it from top to bottom, like a recipe:

| Step | Does |
|---|---|
| `.iter()` | Look at the students one by one |
| `.filter(test)` | Keep the ones that pass |
| `.map(change)` | Turn each student into their name |
| `.collect()` | Put the results in a `Vec` |

Python: `[s.name for s in students if s.average() >= 85]`.

## 2. Iterators are lazy

`.filter()` and `.map()` do **nothing** by themselves. They only describe the work. It starts when something asks for results: `.collect()`, `.sum()`, `.count()` or a `for` loop.

So the chain walks through the list **once**, not once for each step. It usually runs as fast as a hand-written loop.

## 3. ⭐ Collecting into a `Result`

```rust
let grades: Vec<f64> = cells.map(...).collect::<Result<_, _>>()?;
```

Each cell becomes `Ok(number)` or `Err(message)`. Collecting them into a `Result` gives:

| Cells | Result |
|---|---|
| `92`, `88`, `79` | `Ok([92, 88, 79])` |
| `67`, `72`, `abc` | `Err("Farid: \"abc\" is not a grade...")` |

One bad cell spoils the whole row, and `?` passes on the message.

## 4. Questions about a list

| Rust | Python | Question |
|---|---|---|
| `.all(test)` | `all(...)` | Do all pass? |
| `.any(test)` | `any(...)` | Does at least one pass? |
| `.count()` | `len(list(...))` | How many? |
| `.sum::<f64>()` | `sum(...)` | What's the total? |
| `.max_by(compare)` | `max(..., key=...)` | Which is the biggest? |

`.max_by` uses `total_cmp`, for the same reason as sorting in Part 6: decimals have no built-in order.

## 5. Bad data is reported, not hidden

pandas turns an empty cell into `NaN` and quietly leaves it out of the average. Here a broken row is skipped **with a message**, so you know the results are about 5 students and not 7.

---

## 🧯 A mistake, and the REAL compiler error

```rust
let total = students.iter().map(|s| s.grades[column]).sum();
```
```text
error[E0283]: type annotations needed
87 |         let total = students.iter().map(|s| s.grades[column]).sum();
   |             ^^^^^                                             --- type must be known at this point
```
`.sum()` can produce different types. **Fix:** `let total: f64 = ...`, or `.sum::<f64>()`.

## ⚠️ A limit to know

This splits simply at each comma, so `"Smith, John",90` would break. Real programs use the `csv` crate.

## 🏋️ Challenge

1. Print the lowest grade for each subject too.
2. Give each student a letter: A from 90, B from 80, and so on. (Hint: `match` with ranges.)
3. Rewrite `mean` from Part 6 with `.iter().sum()`.

> 🔜 **Part 17:** one function for many types, with generics.
