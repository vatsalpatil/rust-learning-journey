//! # Word Counter (Part 7)
//!
//! Type some text and see how often each word appears, most common first.
//! New ideas in this part:
//! - `HashMap<String, u32>`: Rust's `dict`. Here: word -> how many times.
//! - `.entry(key).or_insert(0)`: "find this key, or create it with 0".
//! - `String` (text you own) vs `&str` (a borrowed view of text).
//! - `.trim_matches(...)` and `.to_lowercase()` to clean up words.

use std::collections::HashMap; // not loaded automatically, unlike Vec
use std::io;

const TOP: usize = 10; // how many words to show

// Reads lines until an empty one, and joins them into one big String.
fn read_text() -> String {
    let mut text = String::new();
    loop {
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("Failed to read line");
        // An empty line (or the end of the input) means "done".
        if line.trim().is_empty() {
            return text;
        }
        // `push_str` glues text onto the end of a String we own.
        text.push_str(&line);
    }
}

// `text: &str`: we only look at the text, so we borrow it.
// The map must OWN its keys (`String`), because it outlives the cleaned-up words.
fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        // Cut punctuation off both ENDS: "\"Hello,\"" -> "Hello". "don't" stays whole.
        // `|c: char| ...` is a closure: "is this character NOT a letter or digit?"
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase(); // "The" and "the" should count as one word
        if word.is_empty() {
            continue; // it was only punctuation, like "-"
        }
        // `.entry(word)`   -> the place in the map for this word
        // `.or_insert(0)`  -> put 0 there if it's new, and give back `&mut` to the number
        // `*... += 1`      -> change the number behind that borrow (see Part 4)
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

// A HashMap has NO order, so copy the pairs into a Vec and sort that.
fn sorted_counts(counts: &HashMap<String, u32>) -> Vec<(&str, u32)> {
    let mut pairs = Vec::new();
    for (word, &count) in counts {
        pairs.push((word.as_str(), count));
    }
    // Compare b with a (not a with b) for biggest first.
    // `.then(...)` breaks ties alphabetically, so the result is always the same.
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    pairs
}

fn main() {
    println!("=== 🔤 Word Counter ===");
    println!("Type or paste some text. Press Enter on an empty line to finish:");

    let text = read_text();
    let counts = count_words(&text); // lend the text, keep it

    if counts.is_empty() {
        println!("📭 No words found.");
        return;
    }

    let mut total = 0;
    for &count in counts.values() {
        total += count;
    }
    println!("📝 {total} words, {} different, {} characters", counts.len(), text.trim().chars().count());

    println!("🏆 Most common:");
    // `.iter().take(TOP)` = at most the first 10. Never crashes on short lists.
    for (word, count) in sorted_counts(&counts).iter().take(TOP) {
        println!("  {word:<15} {count:>3} {}", "█".repeat((*count).min(40) as usize));
    }

    println!("Look up a word:");
    let mut query = String::new();
    io::stdin().read_line(&mut query).expect("Failed to read line");
    let query = query.trim().to_lowercase();
    // `.get()` gives an Option: the word might not be there.
    match counts.get(&query) {
        Some(count) => println!("🔎 \"{query}\" appears {count} time(s)."),
        None => println!("🔎 \"{query}\" isn't in the text."),
    }
}
