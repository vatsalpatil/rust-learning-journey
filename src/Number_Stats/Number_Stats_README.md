# Part 6: Number Stats 📊

A mini version of pandas' `describe()` in the terminal. Type in numbers (or load sample temperatures), then see the count, mean, standard deviation, min, quartiles and max, plus a text histogram.

**Run:** `cargo run --bin number_stats`

**How it works**
1. `main` owns one growable list: `let mut numbers: Vec<f64>`.
2. The menu lends that list to small functions: `&mut numbers` to change it, `&numbers` to look at it.
3. Each statistic gives back an `Option<f64>`: `Some(answer)`, or `None` if there is no answer (an empty list has no average).
4. The quartiles need sorted data, so we sort a **copy** and leave your list in its own order.

**Learned:** `Vec` methods, slices `&[f64]`, borrowed items in loops, `Option` with `?` and `let ... else`, sorting decimals, converting types with `as`.

---

## 🗺️ The big picture

```text
                    main OWNS numbers: Vec<f64>
                                 │
          ┌──────────────────────┴──────────────────────┐
   lends &mut numbers                              lends &numbers
   (may change it)                                 (may only look)
          │                                             │
   add_numbers                                    show_numbers
   remove_number                                  describe ──► mean, std_dev, percentile
                                                  histogram
```

You can see which functions change your data just from their first line:

| Function | Takes | Gives back |
|---|---|---|
| `add_numbers`, `remove_number` | `&mut Vec<f64>` | nothing, they change the list |
| `mean`, `std_dev`, `percentile` | `&[f64]` | `Option<f64>` |
| `sorted_copy` | `&[f64]` | a new `Vec<f64>` |
| `show_numbers`, `describe`, `histogram` | `&[f64]` | nothing, they print |

---

# 📖 Line-by-line explanation

## New idea 1: `Vec`, the growable list

You met `Vec` in the bank's history. Here it's the star.

| Rust | Python | What it does |
|---|---|---|
| `Vec::new()` | `[]` | New empty list |
| `v.push(x)` | `v.append(x)` | Add one item to the end |
| `v.extend_from_slice(&other)` | `v.extend(other)` | Add many items |
| `v.remove(i)` | `v.pop(i)` | Take out item `i` and give it back |
| `v.clear()` | `v.clear()` | Remove everything |
| `v.len()` | `len(v)` | How many items |
| `v.is_empty()` | `not v` | Is it empty? |

One difference from Python: every item must have the **same type**. A `Vec<f64>` can never hold text.

⚠️ `v.remove(i)` **panics** (crashes) if there is no item `i`. That's why `remove_number` checks first:

```rust
Ok(position) if (1..=numbers.len()).contains(&position) => {
```

| Piece | Meaning |
|---|---|
| `1..=numbers.len()` | The range of valid positions, for example 1 to 12 |
| `.contains(&position)` | "Is `position` inside that range?" Python: `position in range(1, n + 1)` |
| `numbers.remove(position - 1)` | People count from 1, a `Vec` counts from 0 |

## New idea 2 ⭐: slices, `&[f64]`

```rust
fn mean(numbers: &[f64]) -> Option<f64> {
```

| Piece | Meaning |
|---|---|
| `&` | **Borrowed**: "let me look at it, you keep it" |
| `[f64]` | Some `f64`s in a row, however many there are |

A slice is a **window onto a list**. It doesn't own or copy the numbers. It only knows where they start and how many there are:

```text
 numbers (Vec, owned by main):  [ 31.5 | 29.0 | 33.2 | 30.1 ]
                                   ▲
 &numbers (slice)  ───────────────┘   length 4
```

**Why `&[f64]` and not `&Vec<f64>`?** A slice accepts more: a `Vec`, an array like `SAMPLE`, or just part of a list (`&numbers[0..3]`). Rust turns `&numbers` into a slice for you.

**Why does `add_numbers` take `&mut Vec<f64>` then?** Because a window can't make the list longer. Only the `Vec` itself can grow.

| You need to... | Take |
|---|---|
| only read the items | `&[f64]` |
| add or remove items | `&mut Vec<f64>` |

## New idea 3: `for &n in numbers`

```rust
for &n in numbers {
    total += n;
}
```

`numbers` is borrowed, so the loop gives you **borrowed items** (`&f64`, arrows to the numbers). Writing `&n` on the left says "unwrap the arrow, give me the plain number".

Without it you'd write the `*` from Part 4: `for n in numbers { total += *n; }`. Both do the same thing.

## New idea 4 ⭐: `Option`, an honest "there is no answer"

What is the average of an empty list? In Python, `sum([]) / len([])` crashes. In Rust, `0.0 / 0.0` doesn't crash. It gives `NaN`, a **silent wrong answer** that spreads through everything after it. So we say it openly:

```rust
if numbers.is_empty() {
    return None;
}
...
Some(total / numbers.len() as f64)
```

`Option<f64>` means "an `f64`, or nothing". Whoever calls `mean` **must** deal with the `None` case, or the program won't compile. This part uses four ways to deal with it:

| Tool | Where | Meaning |
|---|---|---|
| `match` | `print_row` | Do one thing for `Some(v)`, another for `None` (print `-`) |
| `?` | `std_dev` | Take the value out, or leave the function with `None` |
| `let ... else` | `histogram` | Unpack it, or run the `else` block and leave |
| `.copied()` | `describe` | Turn `Option<&f64>` into `Option<f64>` |

### The `?` operator

```rust
let average = mean(numbers)?;
```

It's a short way to write this:

```rust
let average = match mean(numbers) {
    Some(value) => value,
    None => return None,
};
```

It only works inside a function that gives back an `Option` itself.

## New idea 5: `as`, converting number types

```rust
Some(total / numbers.len() as f64)
```

`total` is an `f64`, but `.len()` gives a `usize` (a whole number). Rust never mixes them, so `as f64` converts it.

It also goes the other way: `2.9 as usize` gives `2`. It **cuts off** the decimals, it doesn't round. The histogram uses this to find the right bin.

## New idea 6: sorting decimals

```rust
let mut copy = numbers.to_vec();
copy.sort_by(|a, b| a.total_cmp(b));
```

| Piece | Meaning |
|---|---|
| `.to_vec()` | Copies the slice into a new `Vec`. Python: `list(numbers)` |
| `.sort_by(...)` | "Sort, and here is how to compare two items" |
| `\|a, b\|` | A closure with two inputs, the items being compared |
| `a.total_cmp(b)` | Compares two decimals: smaller, equal or bigger |

Why not just `.sort()`? Because of `NaN` ("not a number"). Is `NaN` bigger than 5? Smaller? Neither, so Rust says decimals have no guaranteed order and refuses. `total_cmp` gives every value a fixed place, including `NaN`.

## New idea 7: text that looks like a number

```rust
Ok(number) if number.is_finite() => numbers.push(number),
```

`"NaN".parse::<f64>()` and `"inf".parse::<f64>()` both **succeed**! One of them would ruin every statistic, so `.is_finite()` lets only normal numbers in.

---

# 🧮 The statistics, step by step

## Standard deviation

"How far are the numbers from the mean, typically?" With `2, 4, 6` (mean 4):

| Number | Distance from mean | Squared |
|---|---|---|
| 2 | -2 | 4 |
| 4 | 0 | 0 |
| 6 | 2 | 4 |

Sum = 8, divided by (3 - 1) = 4, square root = **2**.

We divide by `count - 1`, the **sample** standard deviation. pandas does the same. NumPy's `np.std` divides by `count` unless you pass `ddof=1`, so its answer is a little smaller.

## Percentiles

The 25% value of 12 sorted numbers sits at position `0.25 * 11 = 2.75`. That's between items 2 and 3, so we go 75% of the way from one to the other:

```text
 index:        0      1      2          3
 sorted:     27.6   28.4   29.0       29.9
                             └── 0.75 ──▲ = 29.0 + 0.9 * 0.75 = 29.675
```

pandas uses the same method by default.

## Histogram

The range from min to max is cut into 5 equal bins, and we count how many numbers fall into each:

```rust
let bin = ((n - min) / width) as usize;
counts[bin.min(BINS - 1)] += 1;
```

The largest number lands exactly on the end, which would be bin 5. The indexes only go from 0 to 4, so `.min(BINS - 1)` moves it into the last bin. Without that, the program would crash on almost any list.

---

## 🔎 See it: one outlier, two averages

The sample data has one strange day: 41.2 °C.

| | With 41.2 | Without it | Change |
|---|---|---|---|
| mean | 31.63 | 30.75 | -0.88 |
| 50% (median) | 30.65 | 30.50 | -0.15 |
| std | 3.65 | 2.16 | -1.49 |

One number moved the mean a lot and the median barely. The histogram shows it too, as a lonely bar after an empty bin. Try it: options 2, 5, 6, then remove position 12 and look again.

---

## 🧯 Common mistakes, and the REAL compiler errors

### Mistake 1: `.sort()` on decimals
```text
error[E0277]: the trait bound `f64: Ord` is not satisfied
130 |     copy.sort();
    |          ^^^^ the trait `Ord` is not implemented for `f64`
```
`Ord` means "can always be put in order". **Fix:** `.sort_by(|a, b| a.total_cmp(b))`.

### Mistake 2: forgetting `as f64`
```text
error[E0277]: cannot divide `f64` by `usize`
104 |     Some(total / numbers.len())
    |                ^ no implementation for `f64 / usize`
```
**Fix:** `numbers.len() as f64`.

### Mistake 3: trying to `push` to a slice
```text
error[E0599]: no method named `push` found for mutable reference `&mut [f64]`
```
A slice can't grow. **Fix:** take `&mut Vec<f64>`.

### Mistake 4: using an `Option` as if it were a number
```text
error[E0277]: cannot subtract `Option<f64>` from `f64`
120 |         squares += (n - average).powi(2);
    |                       ^ no implementation for `f64 - Option<f64>`
```
The value is still wrapped in `Some(...)`. **Fix:** unwrap it with `?`, `match` or `let ... else`.

### Mistake 5: giving the list away instead of lending it
```rust
fn total(list: Vec<f64>) -> f64 { ... }

println!("{}", total(numbers));
println!("{}", numbers.len());
```
```text
error[E0382]: borrow of moved value: `numbers`
4 |     println!("{}", total(numbers));
  |                          ------- value moved here
5 |     println!("{}", numbers.len());
  |                    ^^^^^^^ value borrowed here after move
```
Without `&`, the list **moves** into the function and is gone afterwards. **Fix:** take `&[f64]` and call `total(&numbers)`. This is ownership, the topic of Stage 3.

---

## ✨ The short versions

I used plain loops so every step is visible. Once those make sense, Rust has one-liners:

| Loop version | Short version |
|---|---|
| sum in `mean` | `numbers.iter().sum::<f64>()` |
| squares in `std_dev` | `numbers.iter().map(\|n\| (n - average).powi(2)).sum::<f64>()` |
| `fullest` in `histogram` | `counts.iter().max()` (gives an `Option`!) |

## 🐍 Python ↔ 🦀 Rust

| Idea | Python | Rust |
|---|---|---|
| Split a line | `line.split()` | `line.split_whitespace()` |
| Sorted copy | `sorted(v)` | `v.to_vec()` then `.sort_by(...)` |
| First / last item | `v[0]`, `v[-1]` (crash if empty) | `v.first()`, `v.last()` (give an `Option`) |
| Part of a list | `v[0:3]` (a copy) | `&v[0..3]` (a window, no copy) |
| No answer | `None` | `None`, but the compiler makes you handle it |
| Five zeros | `[0] * 5` | `[0; 5]` |
| Repeat text | `"█" * 3` | `"█".repeat(3)` |

---

## 🏋️ Challenge (try it yourself first!)

1. Add a **range** row (max - min) to the summary. What should it show for an empty list?
2. Add a **"Sort the list"** menu option that sorts the real list, not a copy. Does the function need `&[f64]` or `&mut`?
3. Rewrite the sum in `mean` with `.iter().sum::<f64>()`. Do the results stay the same?
4. Add an **outliers** option: print every number more than 2 standard deviations from the mean. (With the sample data it should find 41.2.)
5. 🤔 Delete `.min(BINS - 1)` from `histogram`, load the sample data and run option 6. Read the panic message: which index, and which length?

> 🔜 **Part 7** is a Word Counter: `String` vs `&str`, and `HashMap` (Rust's `dict`).
