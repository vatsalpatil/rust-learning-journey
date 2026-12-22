# Part 17: Generic "Largest" Finder 🧬

One function that finds the largest item in **any** list: numbers, letters, words or your own types. There's nothing to type, just run it.

**Run:** `cargo run --bin largest_finder`

**Learned:** generics `<T>`, trait bounds, writing your own trait, default methods, `&dyn Trait`.

---

# 📖 The new ideas

## 1. ⭐ Generics: a placeholder for a type

Without generics you'd write the same function again and again:

```rust
fn largest_i32(items: &[i32]) -> Option<&i32> { ... }
fn largest_f64(items: &[f64]) -> Option<&f64> { ... }
fn largest_char(items: &[char]) -> Option<&char> { ... }
```

With generics, once:

```rust
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T>
```

| Piece | Meaning |
|---|---|
| `<T>` | "T stands for some type, you'll see which when you call me" |
| `: PartialOrd` | "...but only a type that can be compared with `>`" |
| `&[T]` | A slice of that type |
| `Option<&T>` | A borrow of the winner, or `None` for an empty list |

You've used generics since Part 4: `Vec<T>`, `Option<T>`, `HashMap<K, V>`.

**It costs no speed.** While compiling, Rust writes a separate version for each type you really use.

## 2. ⭐ Traits: a promise

```rust
trait Describe {
    fn name(&self) -> String;            // every type must write this

    fn describe(&self) -> String {       // free, but may be replaced
        format!("This is {}.", self.name())
    }
}
```

| | `City` | `Planet` |
|---|---|---|
| `name` | its own | its own |
| `describe` | its own | the default one |

You've met many traits already: `Debug`, `Clone`, `Copy`, `PartialEq`, `Display`, `Drop`, `From`.

**🐍 Python:** if it has a `.describe()` method, it works, and otherwise it crashes while running ("duck typing"). In Rust the promise is written down and checked first.

## 3. A closure as a parameter

```rust
largest_by(&cities, |c| c.people)
```

Cities can't be compared, but their number of people can. `F: Fn(&T) -> K` means "F is a function that turns an item into something comparable". Python: `max(cities, key=lambda c: c.people)`.

## 4. `&dyn Trait`: different types in one list

A list normally has one type. `[&dyn Describe; 2]` means "two things that can describe themselves, whatever they are".

| | Generic `T: Describe` | `&dyn Describe` |
|---|---|---|
| Type known | while compiling | while running |
| Different types in one list | no | yes |

---

## 🧯 A mistake, and the REAL compiler error

```rust
fn largest<T>(items: &[T]) -> Option<&T> {
```
```text
error[E0369]: binary operation `>` cannot be applied to type `&T`
18 |         if item > best {
   |            ---- ^ ---- &T
help: consider restricting type parameter `T` with trait `PartialOrd`
15 | fn largest<T: std::cmp::PartialOrd>(items: &[T]) -> Option<&T> {
   |             ++++++++++++++++++++++
```
`T` could be anything, also something that can't be compared. The help line has the exact fix.

## 🏋️ Challenge

1. Write a generic `smallest`.
2. Add `impl Describe for i32`. Yes, that's allowed!
3. Add a type `Book` and put it in the `things` list.

> 🔜 **Part 18:** lifetimes, the last hard idea.
