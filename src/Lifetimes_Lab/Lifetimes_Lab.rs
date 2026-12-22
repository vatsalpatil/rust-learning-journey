//! # Lifetimes Mini-Lab (Part 18)
//!
//! Five small experiments with `'a`. No input needed, just run it.
//! New ideas in this part:
//! - Every borrow has a lifetime: how long the borrowed value is still there.
//! - `'a` doesn't change how long anything lives. It only DESCRIBES which borrows
//!   are connected, so the compiler can check them.
//! - When Rust fills it in for you (elision), and when it can't.
//! - Structs that hold a borrow, and `'static`.
//!
//! Lines marked `ERROR:` don't compile. Remove the `//` in front of one to see why.

// One borrow in, one borrow out: the result must come from `text`, so Rust fills
// in the lifetime itself. Written out in full it would be:
//     fn first_word<'a>(text: &'a str) -> &'a str
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

// TWO borrows in. The result could come from either one, so we must say it:
// "the result may only be used while BOTH x and y are still alive".
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if y.len() > x.len() { y } else { x }
}

// The result only ever comes from `text`, so `prefix` doesn't need `'a`.
fn without_prefix<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}

// A struct that BORROWS its text. `'a` = "a Highlight can't outlive the text".
struct Highlight<'a> {
    text: &'a str,
    line: usize,
}

impl<'a> Highlight<'a> {
    // Finds the first line that contains `word`.
    fn find(document: &'a str, word: &str) -> Option<Self> {
        for (i, line) in document.lines().enumerate() {
            if line.contains(word) {
                return Some(Self { text: line.trim(), line: i + 1 });
            }
        }
        None
    }
}

fn main() {
    println!("=== ⏳ Lifetimes Mini-Lab ===");

    println!("\n1. Rust fills in simple lifetimes for you");
    let sentence = String::from("borrow me gently");
    println!("   first word: {}", first_word(&sentence));

    println!("\n2. Two inputs: we have to write 'a");
    let outer = String::from("a long-living text");
    {
        let inner = String::from("short");
        // Fine: the result is used while both texts are alive.
        println!("   longer: {}", longer(&outer, &inner));
    } // `inner` is freed here
    // ERROR: let result;
    // ERROR: { let inner = String::from("a much, much longer text"); result = longer(&outer, &inner); }
    // ERROR: println!("{result}"); // `result` might point to the freed `inner`

    println!("\n3. Only connect what is really connected");
    let url = String::from("https://rust-lang.org");
    let host;
    {
        let prefix = String::from("https://");
        host = without_prefix(&url, &prefix);
    } // `prefix` is freed, but `host` only depends on `url`
    println!("   host: {host}");

    println!("\n4. A struct that holds a borrow");
    let poem = String::from("Roses are red\n  Crabs are too\nRust checks my borrows\nand yours, and you");
    match Highlight::find(&poem, "Rust") {
        Some(h) => println!("   line {}: \"{}\"", h.line, h.text),
        None => println!("   not found"),
    }
    // ERROR: let h = Highlight::find(&poem, "Rust"); drop(poem); println!("{}", h.unwrap().text);

    println!("\n5. 'static: lives as long as the whole program");
    // Text in quotes is stored inside the program itself, so it's always there.
    let motto: &'static str = "Fearless borrowing";
    println!("   {motto}");
}
