# Part 11: Rectangle Calculator 📐

Type two rectangles and see their area and perimeter, whether they're equal, and whether one fits inside the other.

**Run:** `cargo run --bin rectangle_calculator`

**Learned:** `struct`, `impl`, `&self` vs `&mut self`, constructors, `#[derive]`, slice patterns.

You already saw these in Rust Chess (Part 5). Here they are again, one at a time.

---

# 📖 The new ideas

## 1. `struct`: values that belong together

```rust
struct Rectangle {
    width: f64,
    height: f64,
}
```

Without it, every function would need loose numbers: `fits(w1, h1, w2, h2)`. Mix up two of them and nobody notices. With it: `a.can_hold(&b)`.

## 2. `impl`: the methods

```rust
impl Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}
```

| First parameter | Meaning | Example |
|---|---|---|
| `&self` | Look at myself | `area`, `perimeter` |
| `&mut self` | Change myself | `scale` |
| *(none)* | There's no rectangle yet | `new` |

`&self` is the same borrow you know from Part 9. A method is just a function whose first parameter is the thing before the dot.

**🐍 Python:**
```python
class Rectangle:
    def area(self):
        return self.width * self.height
```
In Python you can't see from the outside whether `area` changes the rectangle. In Rust, `&self` promises that it doesn't.

## 3. ⭐ A constructor that can say no

```rust
fn new(width: f64, height: f64) -> Option<Self>
```

`new` isn't special in Rust, it's only a common name. Ours gives `None` for sizes like `-3`. So once you **have** a `Rectangle`, you know it's valid, and `area` doesn't need to check again.

Call it with `::`, because it belongs to the type and not to one rectangle: `Rectangle::new(4.0, 2.0)`.

## 4. `#[derive]`: free abilities

| Derive | Gives you |
|---|---|
| `Debug` | Printing with `{:?}` |
| `Clone`, `Copy` | Copying instead of moving (only for small, simple types) |
| `PartialEq` | Comparing with `==` |

## 5. Slice patterns

```rust
if let [w, h] = parts[..] {
```

"If there are **exactly two** parts, call them `w` and `h`." One part or three parts don't match.

---

## 🧯 A mistake, and the REAL compiler error

```rust
let double = a;
double.scale(2.0);
```
```text
error[E0596]: cannot borrow `double` as mutable, as it is not declared as mutable
104 |     double.scale(2.0);
    |     ^^^^^^ cannot borrow as mutable
help: consider changing this to be mutable
103 |     let mut double = a;
    |         +++
```
`scale` takes `&mut self`, so the variable must be `mut`.

## 🏋️ Challenge

1. Add `diagonal(&self)`. (Hint: `.sqrt()`, or `.hypot()`.)
2. Add a constructor `Rectangle::square(side)`.
3. How many times does B fit into A, side by side?
4. 🤔 Scale by 2 makes the area 4 times as big. What about scale by 3? Why?

> 🔜 **Part 12:** Rusty Bank from Part 4, rebuilt with a `struct`.
