//! # Text Tools (Part 10)
//!
//! Type a sentence and get: first word, longest word, reversed words, reversed
//! letters, a palindrome check, and a capitalised version.
//! New ideas in this part:
//! - Functions that give back a `&str` SLICE of the text they were given (no copying).
//! - `&s[start..end]`: slices of text, counted in BYTES.
//! - Why `s[0]` doesn't exist for text, and `.chars()` instead.
//! - `&mut String`: changing the caller's text in place.

use std::io;

// The result is a window INTO `text`. No new text is created.
fn first_word(text: &str) -> &str {
    // `.find(' ')` = Some(byte position of the first space), or None.
    match text.find(' ') {
        Some(end) => &text[..end], // from the start up to (not including) `end`
        None => text,              // one word only: the whole text
    }
}

fn longest_word(text: &str) -> &str {
    let mut longest = ""; // starts as an empty slice
    for word in text.split_whitespace() {
        // Count characters, not bytes: "é" is 1 character but 2 bytes.
        // `>` (not `>=`) keeps the FIRST word when two are equally long.
        if word.chars().count() > longest.chars().count() {
            longest = word;
        }
    }
    longest
}

// This text doesn't exist yet, so we must build and OWN it: `String`, not `&str`.
fn reverse_words(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().rev().collect();
    words.join(" ") // Python: " ".join(words)
}

fn reverse_letters(text: &str) -> String {
    text.chars().rev().collect() // Python: text[::-1]
}

// "Never odd or even" reads the same both ways if you ignore spaces and capitals.
fn is_palindrome(text: &str) -> bool {
    let clean: String = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    !clean.is_empty() && clean == reverse_letters(&clean)
}

// Changes the caller's String directly, so it gives nothing back.
fn capitalise(text: &mut String) {
    let mut result = String::new();
    let mut start_of_word = true;
    for c in text.chars() {
        if start_of_word {
            // One letter can become several in capitals ("ß" -> "SS"), so
            // `.to_uppercase()` gives a sequence and `.extend` adds all of it.
            result.extend(c.to_uppercase());
        } else {
            result.push(c);
        }
        start_of_word = c.is_whitespace();
    }
    *text = result; // `*` = replace the String that the borrow points to
}

fn main() {
    println!("=== ✂️  Text Tools ===");
    println!("Type a sentence:");
    let mut text = String::new();
    io::stdin().read_line(&mut text).expect("Failed to read line");
    let mut text = text.trim().to_string();
    if text.is_empty() {
        println!("Nothing to work with.");
        return;
    }

    println!("  bytes / characters : {} / {}", text.len(), text.chars().count());
    println!("  first word         : {}", first_word(&text));
    println!("  longest word       : {}", longest_word(&text));
    println!("  words reversed     : {}", reverse_words(&text));
    println!("  letters reversed   : {}", reverse_letters(&text));
    println!("  palindrome?        : {}", if is_palindrome(&text) { "yes" } else { "no" });

    capitalise(&mut text); // the only function that may change `text`
    println!("  capitalised        : {text}");
}
