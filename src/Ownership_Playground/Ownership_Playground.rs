//! # Ownership Playground (Part 9)
//!
//! Seven small experiments with Rust's most important idea. No input needed: run it
//! and read the output next to the code.
//!
//! The three rules of ownership:
//! 1. Every value has exactly ONE owner (a variable).
//! 2. Giving the value to someone else MOVES it. The old owner can't use it anymore.
//! 3. When the owner goes out of scope (at its closing brace), the value is freed.
//!
//! Lines marked `ERROR:` don't compile. Remove the `//` in front of one to see why.

fn title(number: u32, text: &str) {
    println!("\n--- {number}. {text} ---");
}

// Takes ownership: the caller loses the String, and it is freed at the closing brace.
fn eat(food: String) {
    println!("   eat() now owns \"{food}\" and frees it at the end");
}

// Only borrows: the caller keeps the String.
fn look(food: &str) {
    println!("   look() borrowed \"{food}\" for a moment");
}

// Borrows with permission to change.
fn add_cheese(food: &mut String) {
    food.push_str(" + cheese");
}

// Creates a String and gives ownership OUT to the caller.
fn cook() -> String {
    String::from("pasta")
}

// A type that announces when it is freed. `Drop` is a trait (more in Part 17);
// Rust calls `drop` automatically when the owner goes out of scope.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("   🗑️  {} is freed", self.0);
    }
}

fn main() {
    println!("=== 🔑 Ownership Playground ===");

    title(1, "Move: a String has one owner");
    let a = String::from("pizza");
    let b = a; // ownership moves from `a` to `b`. No text is copied.
    println!("   b = {b}");
    // ERROR: println!("{a}"); // borrow of moved value: `a`

    title(2, "Copy: small simple values are copied instead");
    let x = 5;
    let y = x; // numbers, bool and char are `Copy`: both stay usable
    println!("   x = {x}, y = {y}");

    title(3, "Clone: ask for a real second copy");
    let c = b.clone(); // copies the text too. Clear, but it costs work.
    // `.as_ptr()` = where in memory the text lives. Two different places!
    println!("   b = {b}, c = {c}, same memory? {}", b.as_ptr() == c.as_ptr());

    title(4, "Giving a value to a function moves it");
    eat(c);
    // ERROR: println!("{c}"); // `c` moved into eat()

    title(5, "Borrowing: lend it and keep it");
    look(&b);
    look(&b); // as often as you like
    println!("   main still owns \"{b}\"");

    title(6, "Mutable borrow: lend it for changing");
    let mut dinner = cook(); // cook() hands ownership to `dinner`
    add_cheese(&mut dinner);
    println!("   dinner = {dinner}");
    // Many readers OR one writer, never both at once:
    let reader1 = &dinner;
    let reader2 = &dinner;
    println!("   two readers: {reader1} / {reader2}");
    // The readers aren't used after this line, so a writer is allowed again.
    let writer = &mut dinner;
    writer.push('!');
    // ERROR: println!("{reader1}"); // would mean a reader and a writer together
    println!("   after the writer: {dinner}");

    title(7, "Scope: freed exactly at the closing brace");
    let _outer = Noisy("outer");
    {
        let _inner = Noisy("inner");
        println!("   inside the inner block");
    } // `_inner` is freed here
    println!("   back outside, `outer` still lives");
    let early = Noisy("early");
    drop(early); // free it now, without waiting for the brace
    println!("   end of main");
} // `_outer` is freed here
