//! # Temperature Converter in Rust
//!
//! Converts temperatures between Celsius, Fahrenheit and Kelvin. New ideas in this part:
//! - Number types: `f64` (decimal numbers) vs `u32` (whole numbers).
//! - Writing our own functions with inputs (parameters) and a return value.
//! - Reusing functions inside other functions (F -> C -> K).
//! - `if / else if / else`, `==`, `!=`, `&&`, `||`, `<` for making decisions.
//! - `matches!` to check "is it one of these values?".
//! - Tuples `( , , )` to give back several values at once from a `match`.
//! - `unreachable!()` for cases that can never happen.
//! - Reusing what we know from Part 1: `loop`, `read_line`, `parse`, `match`.

// Bring the input/output tools into scope so we can read what the user types.
use std::io;

// ---------------------------------------------------------------------------
// Conversion functions
// Each one takes a temperature (`f64`) and gives back the converted one (`f64`).
// ---------------------------------------------------------------------------

// Celsius -> Fahrenheit.
// - `celsius: f64` is the input (parameter). `f64` = a decimal number like 36.6.
// - `-> f64` means "this function gives back an f64".
// - The last line has NO semicolon, so its value is what the function returns.
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

// Fahrenheit -> Celsius (the reverse formula).
// Written with `9.0`, not `9`, because Rust never mixes decimal (`f64`) and
// whole numbers (`i32`) in maths: both sides must be the same type.
fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

// Celsius -> Kelvin. Kelvin is just Celsius shifted by 273.15.
fn celsius_to_kelvin(celsius: f64) -> f64 {
    celsius + 273.15
}

// Fahrenheit -> Kelvin, by REUSING the two functions above.
// Read it from the inside out: first F -> C, then C -> K.
// If a formula ever has a bug, we only fix it in one place.
fn fahrenheit_to_kelvin(fahrenheit: f64) -> f64 {
    celsius_to_kelvin(fahrenheit_to_celsius(fahrenheit))
}

// Kelvin -> Celsius: undo the 273.15 shift.
fn kelvin_to_celsius(kelvin: f64) -> f64 {
    kelvin - 273.15
}

// Kelvin -> Fahrenheit, again reusing functions: first K -> C, then C -> F.
fn kelvin_to_fahrenheit(kelvin: f64) -> f64 {
    celsius_to_fahrenheit(kelvin_to_celsius(kelvin))
}

// ---------------------------------------------------------------------------
// Input helper
// ---------------------------------------------------------------------------

// Reads one line from the keyboard and gives it back as text (`String`).
// We need input 2 times in this program (choice + temperature),
// so we write the code once and reuse it.
fn read_input() -> String {
    // An empty, changeable (`mut`) text box to hold what the user types.
    let mut input = String::new();

    // Wait for the user to type a line and press Enter.
    // `&mut input` lends our box to `read_line` so it can fill it.
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    // `.trim()` removes the Enter key (and spaces) from both ends.
    // `.to_string()` turns the trimmed view back into an owned `String` we can return.
    input.trim().to_string()
}

// ---------------------------------------------------------------------------
// The program starts here
// ---------------------------------------------------------------------------

fn main() {
    println!("=== Temperature Converter ===");

    // Keep showing the menu again and again until the user picks Quit (7).
    loop {
        // Show the menu. `\n` prints an empty line first.
        println!("\nChoose an option:");
        println!("  1) Celsius -> Fahrenheit");
        println!("  2) Fahrenheit -> Celsius");
        println!("  3) Celsius -> Kelvin");
        println!("  4) Fahrenheit -> Kelvin");
        println!("  5) Kelvin -> Celsius");
        println!("  6) Kelvin -> Fahrenheit");
        println!("  7) Quit");

        println!("Enter the choice:");

        // Read the menu choice as text, e.g. "1".
        let choice = read_input();


        // `if` checks a condition. `==` means "is equal to" (one `=` puts a value in a box).
        if choice == "7" {
            println!("Goodbye! 👋");
            break;
        } else if !matches!(choice.as_str(), "1" | "2" | "3" | "4" | "5" | "6") {
            // `matches!` asks "is it one of these?". `|` means "or", `!` in front means "not".
            println!("Please type 1, 2, 3, 4, 5, 6 or 7.");
            continue;
        }

        println!("Enter the temperature:");

        // Same idea as the Guessing Game, but parsing into `f64` so decimals like 36.6 work.
        let temperature: f64 = match read_input().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("That's not a number. Try again.");
                continue;
            }
        };

        // Kelvin starts at absolute zero, so it can never be negative.
        // `||` means "or", `<` means "less than".
        if (choice == "5" || choice == "6") && temperature < 0.0 {
            println!("Kelvin can't be below 0 (absolute zero)!");
            continue;
        }

        // One `match` gives back 3 values at once in a tuple `( , , )`:
        // the converted number, the unit we started from, and the unit we converted to.
        // `let (result, from, to) = ...` unpacks the tuple into 3 boxes.
        let (result, from, to) = match choice.as_str() {
            "1" => (celsius_to_fahrenheit(temperature), "°C", "°F"),
            "2" => (fahrenheit_to_celsius(temperature), "°F", "°C"),
            "3" => (celsius_to_kelvin(temperature), "°C", "K"),
            "4" => (fahrenheit_to_kelvin(temperature), "°F", "K"),
            "5" => (kelvin_to_celsius(temperature), "K", "°C"),
            "6" => (kelvin_to_fahrenheit(temperature), "K", "°F"),
            _ => unreachable!(), // We already checked for invalid choices above
        };

        // `{:.2}` prints the number with 2 digits after the decimal point.
        println!("{temperature:.2}{from} = {result:.2}{to}");
    }
}



// ---------------------------------------------------------------------------
// Tests, added in Part 19. Run: cargo test --bin temperature_converter
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    // Decimals are never compared with ==, only "very close".
    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn known_temperatures() {
        assert!(close(celsius_to_fahrenheit(100.0), 212.0));
        assert!(close(fahrenheit_to_celsius(32.0), 0.0));
        assert!(close(celsius_to_kelvin(0.0), 273.15));
        assert!(close(kelvin_to_fahrenheit(273.15), 32.0));
    }

    #[test]
    fn there_and_back_again() {
        for t in [-40.0, 0.0, 36.6, 1000.0] {
            assert!(close(fahrenheit_to_celsius(celsius_to_fahrenheit(t)), t));
            assert!(close(kelvin_to_celsius(celsius_to_kelvin(t)), t));
            assert!(close(kelvin_to_fahrenheit(fahrenheit_to_kelvin(t)), t));
        }
    }
}
