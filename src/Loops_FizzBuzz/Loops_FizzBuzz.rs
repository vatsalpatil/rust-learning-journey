//! # Multiplication Table & FizzBuzz in Rust
//!
//! Three small loop programs in one menu. New ideas in this part:
//! - `for` loops over ranges: `1..=10` (10 included) and `1..11` (11 NOT included).
//! - `while` loops: repeat while a condition is true.
//! - The remainder operator `%` (e.g. `10 % 3 == 1`) to test "is it divisible?".
//! - `.rev()` to walk a range backwards.
//! - `u32` again, plus a helper that keeps asking until it gets a valid number.
//! - Reusing what we know: functions, `loop`, `match`, `if / else if / else`.

// Bring the input/output tools into scope so we can read what the user types.
use std::io;

// ---------------------------------------------------------------------------
// Input helpers
// ---------------------------------------------------------------------------

// Reads one line from the keyboard and gives it back as trimmed text.
fn read_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

// Keeps asking until the user types a valid whole number (0 or more).
// This is the `read_number` idea from the Guessing Game Q&A, now for real.
fn read_number() -> u32 {
    loop {
        match read_input().parse() {
            // `return` gives the number back AND leaves the function (and the loop) right away.
            Ok(num) => return num,
            Err(_) => println!("Please type a whole number like 7:"),
        }
    }
}

// ---------------------------------------------------------------------------
// Program 1: Multiplication table  →  learns `for` + range
// ---------------------------------------------------------------------------

fn multiplication_table(number: u32) {
    // `for i in 1..=10` means: give `i` the values 1, 2, 3 ... 10, one per round.
    // `..=` includes the last number (10). `1..10` would stop at 9.
    // Python: `for i in range(1, 11):`
    for i in 1..=10 {
        // `{number:>2}` = print `number` right-aligned in 2 spaces, so the columns line up.
        println!("{number:>2} x {i:>2} = {:>4}", number * i);
    }
}

// ---------------------------------------------------------------------------
// Program 2: FizzBuzz  →  learns `%` (remainder)
// ---------------------------------------------------------------------------

// The classic interview puzzle. For each number from 1 to `limit`:
// - divisible by 3 AND 5 → "FizzBuzz"
// - divisible by 3       → "Fizz"
// - divisible by 5       → "Buzz"
// - otherwise            → the number itself
fn fizzbuzz(limit: u32) {
    for n in 1..=limit {
        // `n % 3` is the REMAINDER after dividing by 3. If it's 0, n is divisible by 3.
        // Check 15 first! If we checked 3 first, 15 would print "Fizz" and stop there.
        if n % 15 == 0 {
            println!("FizzBuzz");
        } else if n % 3 == 0 {
            println!("Fizz");
        } else if n % 5 == 0 {
            println!("Buzz");
        } else {
            println!("{n}");
        }
    }
}

// ---------------------------------------------------------------------------
// Program 3: Countdown  →  learns `while` and `.rev()`
// ---------------------------------------------------------------------------

fn countdown(start: u32) {
    // Version A: `while` keeps repeating as long as the condition is true.
    // We must change `count` ourselves, so it needs `mut`.
    let mut count = start;
    while count > 0 {
        print!("{count}... "); // `print!` (no "ln") stays on the same line
        count -= 1; // short for `count = count - 1`
    }
    println!("🚀 Liftoff!");

    // Version B: the same countdown with `for` and a reversed range.
    // `.rev()` walks the range backwards: start, start-1, ... 1.
    for n in (1..=start).rev() {
        print!("{n}... ");
    }
    println!("🚀 Liftoff again, with for + .rev()!");
}

// ---------------------------------------------------------------------------
// The program starts here
// ---------------------------------------------------------------------------

fn main() {
    println!("=== Loops Playground ===");

    loop {
        println!("\nChoose an option:");
        println!("  1) Multiplication table");
        println!("  2) FizzBuzz");
        println!("  3) Countdown");
        println!("  4) Quit");
        println!("Enter the choice:");

        // `match` on the text the user typed, like Part 2's tuple match.
        match read_input().as_str() {
            "1" => {
                println!("Which number's table?");
                let number = read_number();
                multiplication_table(number);
            }
            "2" => {
                println!("FizzBuzz up to which number?");
                let limit = read_number();
                fizzbuzz(limit);
            }
            "3" => {
                println!("Count down from?");
                let start = read_number();
                countdown(start);
            }
            "4" => {
                println!("Goodbye! 👋");
                break;
            }
            _ => println!("Please type 1, 2, 3 or 4."),
        }
    }
}
