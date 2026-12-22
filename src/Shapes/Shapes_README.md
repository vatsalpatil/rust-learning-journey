# Part 13: Traffic Light & Shapes 🚦🔷

Two small demos of `enum`: a traffic light that knows what comes next, and shapes that each carry their own measurements.

**Run:** `cargo run --bin shapes`

**Learned:** `enum`, enums with data, `match` that covers everything, `Option` as an ordinary enum.

---

# 📖 The new ideas

## 1. `enum`: one of a fixed list

```rust
enum Light { Red, Green, Yellow }
```

A `Light` is always exactly one of these three. With text you could write `"gren"` by accident, and nobody would tell you. `Light::Gren` doesn't compile.

| | Means |
|---|---|
| `struct` | this **and** that (width *and* height) |
| `enum` | this **or** that (red *or* green *or* yellow) |

## 2. ⭐ `match` must cover everything

```rust
fn next(self) -> Light {
    match self {
        Light::Red => Light::Green,
        Light::Green => Light::Yellow,
        Light::Yellow => Light::Red,
    }
}
```

There's no `_` arm on purpose. If you add a fourth light later, Rust shows you **every** `match` that needs an update. A `_` would hide them.

## 3. ⭐ Enums that carry data

```rust
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { a: f64, b: f64, c: f64 },
}
```

Each option has its own contents. A circle has no height, so you can't ask for it by mistake. `match` checks which one it is **and** unpacks the contents:

```rust
Shape::Circle { radius } => Some(PI * radius * radius),
```

`Shape::Circle { .. }` means "a circle, and I don't need the contents".

## 4. `Option` was an enum all along

```rust
enum Option<T> {
    Some(T),
    None,
}
```

That's really how it's defined in Rust's standard library. `Result` is one too: `Ok(T)` or `Err(E)`. Nothing magic.

Here, `area` gives `None` for a triangle with sides 1, 2 and 10. Two short sides that together are shorter than the long one can never meet.

---

## 🧯 A mistake, and the REAL compiler error

Remove the `Light::Yellow` line from `seconds`:
```text
error[E0004]: non-exhaustive patterns: `Light::Yellow` not covered
31 |         match self {
   |               ^^^^ pattern `Light::Yellow` not covered
```

## 🏋️ Challenge

1. Add a light `BlinkingYellow` for the night. Follow the compiler errors until it works.
2. Add `perimeter()` to the shapes.
3. Add a shape `Square { side }`. Which code can you now make simpler?

> 🔜 **Part 14:** a To-Do List, split over several files.
