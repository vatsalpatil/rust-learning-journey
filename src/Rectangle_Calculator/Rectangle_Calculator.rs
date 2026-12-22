//! # Rectangle Calculator (Part 11)
//!
//! Type two rectangles, then see their area, perimeter, and whether one fits in the other.
//! New ideas in this part (Chess previewed them, now slowly):
//! - `struct`: your own type that groups values. Like a Python class with only data.
//! - `impl`: the methods of that type. `&self` = "look at myself".
//! - `Rectangle::new(...)`: an associated function (no `self`), used as a constructor.
//! - `#[derive(Debug, Clone, Copy, PartialEq)]`: let Rust write common abilities for you.

use std::io;

// `Debug`     -> can be printed with {:?}
// `Clone/Copy`-> is copied like a number instead of moved (fine: it's just 2 numbers)
// `PartialEq` -> can be compared with ==
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    // No `self` here: there is no rectangle yet, this function MAKES one.
    // It gives back an Option, so a Rectangle with a bad size can never exist.
    // `Self` is short for `Rectangle`.
    fn new(width: f64, height: f64) -> Option<Self> {
        if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
            // Same as `Self { width: width, height: height }`.
            Some(Self { width, height })
        } else {
            None
        }
    }

    // `&self` = borrow the rectangle, only to look. Python: `def area(self):`
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }

    fn is_square(&self) -> bool {
        self.width == self.height
    }

    // Gives back a NEW rectangle, and leaves this one as it was.
    fn rotated(&self) -> Self {
        Self { width: self.height, height: self.width }
    }

    // Does `other` fit inside me, turned a quarter if needed?
    fn can_hold(&self, other: &Rectangle) -> bool {
        let turned = other.rotated();
        (self.width >= other.width && self.height >= other.height)
            || (self.width >= turned.width && self.height >= turned.height)
    }

    // `&mut self` = borrow the rectangle to CHANGE it.
    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }
}

// Asks until it gets a valid rectangle. None = the input ended.
fn read_rectangle(name: &str) -> Option<Rectangle> {
    loop {
        println!("Width and height of {name} (for example: 4 2.5):");
        let mut line = String::new();
        if io::stdin().read_line(&mut line).expect("Failed to read line") == 0 {
            return None;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        // A SLICE PATTERN: matches only when there are exactly two items.
        if let [w, h] = parts[..] {
            if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                if let Some(rectangle) = Rectangle::new(w, h) {
                    return Some(rectangle);
                }
            }
        }
        println!("❌ Please type two numbers above 0.");
    }
}

fn report(name: &str, r: &Rectangle) {
    println!("📐 {name}: {r:?}"); // {:?} uses the derived Debug
    println!("   area {:.2}, perimeter {:.2}, square: {}", r.area(), r.perimeter(), r.is_square());
}

fn main() {
    println!("=== 📐 Rectangle Calculator ===");
    let Some(a) = read_rectangle("A") else { return };
    let Some(b) = read_rectangle("B") else { return };

    report("A", &a);
    report("B", &b);
    println!("Same size?      {}", a == b); // thanks to PartialEq
    println!("B fits in A?    {}", a.can_hold(&b));
    println!("A fits in B?    {}", b.can_hold(&a));

    let mut double = a; // a COPY (Copy trait), so `a` stays unchanged
    double.scale(2.0);
    println!("A scaled by 2:  area {:.2} (that's {}x the area of A)", double.area(), double.area() / a.area());
}
