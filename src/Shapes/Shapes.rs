//! # Traffic Light & Shapes (Part 13)
//!
//! Two small demos of `enum`: a traffic light that knows what comes next, and shapes
//! that each carry their own measurements.
//! New ideas in this part:
//! - `enum`: a value that is exactly ONE of a fixed list of options.
//! - Enums that carry data: `Circle { radius }`, `Rectangle { width, height }`.
//! - `match` must cover every option. Add one, and the compiler shows what to update.
//! - `Option` is just an enum too: `Some(value)` or `None`.

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    fn next(self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
            // No `_` needed: these three are ALL the options, and Rust knows it.
        }
    }

    fn seconds(self) -> u32 {
        match self {
            Light::Red => 30,
            Light::Green => 25,
            Light::Yellow => 5,
        }
    }

    fn emoji(self) -> &'static str {
        match self {
            Light::Red => "🔴",
            Light::Green => "🟢",
            Light::Yellow => "🟡",
        }
    }
}

// One type, three different kinds of content. In Python you'd need three classes.
#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { a: f64, b: f64, c: f64 }, // the three sides
}

impl Shape {
    // Not every triangle exists: sides 1, 2 and 10 can't meet. So: Option.
    fn area(&self) -> Option<f64> {
        match self {
            // The pattern unpacks the data inside.
            Shape::Circle { radius } => Some(PI * radius * radius),
            Shape::Rectangle { width, height } => Some(width * height),
            Shape::Triangle { a, b, c } => {
                if a + b <= *c || a + c <= *b || b + c <= *a {
                    return None;
                }
                // Heron's formula: the area from the three sides alone.
                let s = (a + b + c) / 2.0;
                Some((s * (s - a) * (s - b) * (s - c)).sqrt())
            }
        }
    }

    fn name(&self) -> &str {
        match self {
            Shape::Circle { .. } => "circle", // `..` = "there's more, I don't need it"
            Shape::Rectangle { width, height } if width == height => "square",
            Shape::Rectangle { .. } => "rectangle",
            Shape::Triangle { .. } => "triangle",
        }
    }
}

// Which shape is biggest? None if no shape has an area.
fn biggest(shapes: &[Shape]) -> Option<&Shape> {
    let mut best: Option<(&Shape, f64)> = None;
    for shape in shapes {
        let Some(area) = shape.area() else { continue };
        match best {
            Some((_, record)) if record >= area => {} // the old one stays the best
            _ => best = Some((shape, area)),
        }
    }
    best.map(|(shape, _)| shape) // keep the shape, drop the number
}

fn main() {
    println!("=== 🚦 Traffic Light ===");
    let mut light = Light::Red;
    let mut clock = 0;
    for _ in 0..5 {
        println!("  {clock:>3}s  {} {light:?} for {} seconds", light.emoji(), light.seconds());
        clock += light.seconds();
        light = light.next();
    }

    println!("\n=== 🔷 Shapes ===");
    let shapes = [
        Shape::Circle { radius: 2.0 },
        Shape::Rectangle { width: 4.0, height: 3.5 },
        Shape::Rectangle { width: 3.0, height: 3.0 },
        Shape::Triangle { a: 3.0, b: 4.0, c: 5.0 },
        Shape::Triangle { a: 1.0, b: 2.0, c: 10.0 },
    ];
    for shape in &shapes {
        match shape.area() {
            Some(area) => println!("  {:<10} area {area:>6.2}", shape.name()),
            None => println!("  {:<10} impossible: {shape:?}", shape.name()),
        }
    }
    if let Some(shape) = biggest(&shapes) {
        println!("🏆 Biggest: {shape:?}");
    }
}
