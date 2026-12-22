//! # Generic "Largest" finder (Part 17)
//!
//! One function that finds the largest item in ANY list: numbers, letters, words,
//! or our own types. No input needed, just run it.
//! New ideas in this part:
//! - Generics `<T>`: write the code once, use it for many types.
//! - Trait bounds `T: PartialOrd`: "any type, as long as it can be compared".
//! - Your own `trait`: a promise that a type has certain methods.
//! - Default methods, `impl Trait for Type`, and `&dyn Trait` for mixed lists.

use std::fmt::Display;

// `<T: PartialOrd>`: T is a placeholder for a type that supports `>` and `<`.
// Rust writes a separate, fast version for each type you use it with.
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?; // empty list: give back None right away
    for item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

// Longer bounds go in a `where` block. `K` is what we compare BY, so this also
// works for types that can't be compared themselves.
fn largest_by<T, K, F>(items: &[T], key: F) -> Option<&T>
where
    K: PartialOrd,
    F: Fn(&T) -> K, // F is any closure that turns an item into a key
{
    let mut best = items.first()?;
    for item in items {
        if key(item) > key(best) {
            best = item;
        }
    }
    Some(best)
}

// A trait is a promise: "every type with this trait has these methods".
trait Describe {
    fn name(&self) -> String; // no body: each type must write its own

    // Has a body: types get it for free, and may replace it.
    fn describe(&self) -> String {
        format!("This is {}.", self.name())
    }
}

struct City {
    name: String,
    people: u32,
}

struct Planet {
    name: String,
    moons: u32,
}

impl Describe for City {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn describe(&self) -> String {
        format!("{} is a city with {} people.", self.name, self.people)
    }
}

impl Describe for Planet {
    fn name(&self) -> String {
        format!("planet {} ({} moons)", self.name, self.moons)
    }
    // No `describe` here, so Planet uses the default one.
}

// A generic STRUCT: a pair of any type.
struct Pair<T> {
    left: T,
    right: T,
}

// These methods exist only for pairs whose type can be compared AND printed.
impl<T: PartialOrd + Display> Pair<T> {
    fn show_larger(&self) {
        let larger = if self.left > self.right { &self.left } else { &self.right };
        println!("  larger of {} and {}: {larger}", self.left, self.right);
    }
}

fn main() {
    println!("=== 🧬 Largest Finder ===");

    println!("One function, many types:");
    println!("  numbers : {:?}", largest(&[3, 42, 7]));
    println!("  decimals: {:?}", largest(&[2.5, -1.0, 2.25]));
    println!("  letters : {:?}", largest(&['r', 'u', 's', 't']));
    println!("  words   : {:?}  (last in the alphabet)", largest(&["apple", "pear", "fig"]));
    let nothing: [i32; 0] = [];
    println!("  empty   : {:?}", largest(&nothing));

    println!("Largest by a rule of your choice:");
    println!("  longest word: {:?}", largest_by(&["apple", "strawberry", "fig"], |w| w.len()));

    let cities = [
        City { name: "Surat".to_string(), people: 4_500_000 },
        City { name: "Oslo".to_string(), people: 700_000 },
    ];
    if let Some(city) = largest_by(&cities, |c| c.people) {
        println!("  biggest city: {}", city.name);
    }

    println!("A generic struct:");
    Pair { left: 10, right: 3 }.show_larger();
    Pair { left: "cat", right: "dog" }.show_larger();

    println!("A trait shared by different types:");
    let mars = Planet { name: "Mars".to_string(), moons: 2 };
    // `&dyn Describe` = "some type with this trait, find out which while running".
    // That's how ONE list can hold different types.
    let things: [&dyn Describe; 2] = [&cities[0], &mars];
    for thing in things {
        println!("  {}", thing.describe());
    }
}
