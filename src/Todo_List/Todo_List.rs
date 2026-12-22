//! # To-Do List in memory (Part 14)
//!
//! A to-do list split over three files, each with one job:
//! - `task.rs`      : what ONE task is
//! - `list.rs`      : what you can do with MANY tasks
//! - `Todo_List.rs` : this file, talks to the user
//!
//! New ideas in this part:
//! - `mod task;`: "there's a file task.rs, include it as a module".
//! - `pub` or private: a file decides what other files may use.
//! - `use crate::...`: the path to something in another module.

mod list;
mod task;

use list::TodoList;
use std::io;

fn show(list: &TodoList) {
    if list.tasks().is_empty() {
        println!("📭 Nothing to do!");
        return;
    }
    for (i, task) in list.tasks().iter().enumerate() {
        let mark = if task.is_done() { "✅" } else { "⬜" };
        println!("  {}. {mark} {}", i + 1, task.text);
    }
    println!("  {} still open", list.open_count());
}

fn main() {
    println!("=== ✅ To-Do List ===");
    println!("Commands: add <task> | done <number> | remove <number> | clean | show | quit");
    let mut list = TodoList::new();

    loop {
        let mut line = String::new();
        if io::stdin().read_line(&mut line).expect("Failed to read line") == 0 {
            break; // the input has ended
        }
        let line = line.trim();
        let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        // Not a number? Then 0, which is never a valid task number.
        let number: usize = rest.parse().unwrap_or(0);

        match command {
            "add" if rest.is_empty() => println!("Add what? For example: add buy milk"),
            "add" => list.add(rest),
            "done" => match list.toggle(number) {
                Some(task) if task.is_done() => println!("🎉 Finished: {}", task.text),
                Some(task) => println!("↩️  Open again: {}", task.text),
                None => println!("❌ No task \"{rest}\"."),
            },
            "remove" => match list.remove(number) {
                Some(task) => println!("🗑️  Removed: {}", task.text),
                None => println!("❌ No task \"{rest}\"."),
            },
            "clean" => println!("🧹 Removed {} finished task(s).", list.clean()),
            "show" => show(&list),
            "quit" => break,
            _ => println!("I don't know \"{line}\"."),
        }
    }
    println!("👋 Bye! (This list is gone now. Part 15 saves it to a file.)");
}
