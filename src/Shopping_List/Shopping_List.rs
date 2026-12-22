//! # Shopping List (Part 8)
//!
//! Add, show, remove, search and sort items with typed commands like `add milk`.
//! New ideas in this part:
//! - `.split_once(' ')`: cut "add milk" into the command and the rest.
//! - `.iter().any(...)` and `.position(...)`: search a list.
//! - `if let Some(x) = ...`: act only when there is a value.
//! - `Option<String>` from `read_line`: noticing when the input has ended.

use std::io;

// Gives back None when the input has ended (Ctrl+Z on Windows, Ctrl+D elsewhere).
fn read_line() -> Option<String> {
    let mut input = String::new();
    // `read_line` tells us how many bytes it read. 0 = nothing more will ever come.
    let bytes = io::stdin().read_line(&mut input).expect("Failed to read line");
    if bytes == 0 {
        return None;
    }
    Some(input.trim().to_string())
}

// Is this item already on the list? Ignores upper/lower case.
// `items: &[String]` = a read-only view of the list (a slice, Part 6).
fn find(items: &[String], name: &str) -> Option<usize> {
    // `.position(test)` gives Some(index) of the first match, or None.
    items.iter().position(|item| item.to_lowercase() == name.to_lowercase())
}

// Accepts a number ("2") or a name ("milk") and gives back the index.
fn which_item(items: &[String], text: &str) -> Option<usize> {
    match text.parse::<usize>() {
        Ok(n) if n >= 1 && n <= items.len() => Some(n - 1),
        _ => find(items, text),
    }
}

fn show(items: &[String]) {
    if items.is_empty() {
        println!("📭 The list is empty.");
        return;
    }
    println!("🛒 {} item(s):", items.len());
    for (i, item) in items.iter().enumerate() {
        println!("  {}. {item}", i + 1);
    }
}

fn main() {
    println!("=== 🛒 Shopping List ===");
    println!("Commands: add <item> | remove <number or item> | show | sort | clear | quit");

    let mut items: Vec<String> = Vec::new();

    // `while let`: keep looping as long as read_line gives Some(...).
    while let Some(line) = read_line() {
        // "add brown bread" -> ("add", "brown bread"). "show" has no space, so
        // `.split_once` gives None and we use the whole line with empty details.
        let (command, rest) = line.split_once(' ').unwrap_or((line.as_str(), ""));
        let rest = rest.trim();

        // A match on TWO things at once: the command, and whether details are missing.
        match (command, rest.is_empty()) {
            ("add", false) => {
                if let Some(i) = find(&items, rest) {
                    println!("⚠️  {} is already on the list (number {}).", items[i], i + 1);
                } else {
                    items.push(rest.to_string()); // the list must OWN its text
                    println!("✅ Added {rest}.");
                }
            }
            ("remove", false) => {
                if let Some(i) = which_item(&items, rest) {
                    let removed = items.remove(i); // takes it out AND gives it to us
                    println!("🗑️  Removed {removed}.");
                } else {
                    println!("❌ Can't find \"{rest}\".");
                }
            }
            ("add" | "remove", true) => println!("Which item? For example: {command} milk"),
            ("show", _) => show(&items),
            ("sort", _) => {
                // Text CAN be sorted directly, but capitals would come first.
                // Sorting by the lowercase version feels natural.
                items.sort_by_key(|item| item.to_lowercase());
                show(&items);
            }
            ("clear", _) => {
                items.clear();
                println!("🧹 List cleared.");
            }
            ("quit", _) => break,
            _ => println!("I don't know \"{line}\"."),
        }
    }
    println!("👋 Bye! {} item(s) left to buy.", items.len());
}
