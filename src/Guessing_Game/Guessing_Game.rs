//! # Guessing Game in Rust
//!
//! A classic beginner-friendly console game built to learn Rust fundamentals:
//! - Importing standard library (`std`) modules and external crates (`rand`).
//! - Standard input / output handling (`io::stdin`).
//! - Variables, mutability (`mut`), and type conversion (string to integer).
//! - Flow control using infinite loops (`loop`), `match`, and error handling (`Result`).

// Brings `Ordering` enum into scope for comparisons (Less, Greater, Equal)
use std::cmp::Ordering;

// Brings standard I/O library into scope for reading user input from the terminal
use std::io;

// Trait from the `rand` crate that provides the `.random_range()` method
use rand::RngExt;

fn main() {
    println!("=== Welcome to the Guessing Game! ===");

    // Generate a secret random number between 1 and 100 (inclusive: 1..=100)
    // - `rand::rng()` gives us the local thread's random number generator.
    // - `.random_range(1..=100)` picks an integer in that range.
    let secret_number = rand::rng().random_range(1..=100);

    // Infinite loop: allows the player to guess repeatedly until they win
    loop {
        println!("\nPlease input your guess:");

        // Create a new, empty, mutable String to store user input.
        // In Rust, variables are immutable by default, so we use `mut`.
        let mut guess = String::new();

        // Read a line from standard input and append it into the `guess` buffer.
        // `&mut guess` passes a mutable reference to the string.
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // Parse and validate the input:
        // 1. `.trim()`: removes leading/trailing whitespace and the newline (\n or \r\n).
        // 2. `.parse()`: attempts to convert the string to a `u32` (unsigned 32-bit integer).
        // 3. `match`: handles the `Result` returned by `parse()`:
        //    - `Ok(num)`: returns the valid number.
        //    - `Err(_)`: displays a message and `continue` restarts the loop for a new attempt.
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input! Please type a valid whole number.");
                continue;
            }
        };

        println!("You guessed: {}", guess);

        // Compare the guess with the secret number using `.cmp()`
        // `.cmp(&secret_number)` returns an `Ordering` enum variant: Less, Greater, or Equal
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small! Try a higher number."),
            Ordering::Greater => println!("Too big! Try a lower number."),
            Ordering::Equal => {
                println!("🎉 Congratulations! You guessed the number! You win!");
                break; // Exit the loop and end the program
            }
        }
    }
}


