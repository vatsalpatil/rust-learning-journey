//! # To-Do List saved to a file (Part 15)
//!
//! The to-do list again, but it's still there after you quit.
//! Run: `cargo run --bin todo_file` (or give your own file: `-- my_list.txt`)
//! New ideas in this part:
//! - `std::fs::read_to_string` / `std::fs::write`: reading and writing files.
//! - `?` on a `Result`: "if this failed, stop and hand the error to my caller".
//! - Your own error type that covers different kinds of failure.
//! - `impl From<io::Error>`: lets `?` convert errors automatically.
//! - `main` that gives back an `ExitCode`.
//!
//! File format, one task per line: `[x] done task` or `[ ] open task`.

use std::process::ExitCode;
use std::{env, fmt, fs, io};

#[derive(Debug)]
enum TodoError {
    File(io::Error),                       // wraps the error from the system
    BadLine { number: usize, text: String }, // the file has a line we can't read
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TodoError::File(error) => write!(f, "problem with the file: {error}"),
            TodoError::BadLine { number, text } => {
                write!(f, "line {number} should start with [ ] or [x], but it is: {text}")
            }
        }
    }
}

// Marks our type as a real error, so it works with other Rust error tools.
impl std::error::Error for TodoError {}

// "How to make a TodoError from an io::Error". `?` uses this by itself.
impl From<io::Error> for TodoError {
    fn from(error: io::Error) -> Self {
        TodoError::File(error)
    }
}

struct Task {
    text: String,
    done: bool,
}

fn load(path: &str) -> Result<Vec<Task>, TodoError> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        // No file yet is normal on the first run: start with an empty list.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        // Anything else is a real problem. `.into()` uses our `From` above.
        Err(error) => return Err(error.into()),
    };

    let mut tasks = Vec::new();
    for (i, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        // `strip_prefix` gives the rest of the line if it starts that way, else None.
        if let Some(text) = line.strip_prefix("[x] ") {
            tasks.push(Task { text: text.to_string(), done: true });
        } else if let Some(text) = line.strip_prefix("[ ] ") {
            tasks.push(Task { text: text.to_string(), done: false });
        } else {
            // Stop instead of skipping: saving later would erase the user's line!
            return Err(TodoError::BadLine { number: i + 1, text: line.to_string() });
        }
    }
    Ok(tasks)
}

fn save(path: &str, tasks: &[Task]) -> Result<(), TodoError> {
    let mut content = String::new();
    for task in tasks {
        let mark = if task.done { "x" } else { " " };
        content.push_str(&format!("[{mark}] {}\n", task.text));
    }
    fs::write(path, content)?; // io::Error becomes TodoError here
    Ok(())
}

fn show(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("📭 Nothing to do!");
    }
    for (i, task) in tasks.iter().enumerate() {
        println!("  {}. {} {}", i + 1, if task.done { "✅" } else { "⬜" }, task.text);
    }
}

// The whole program, as a function that may fail. Every `?` ends up in `main`.
fn run(path: &str) -> Result<(), TodoError> {
    let mut tasks = load(path)?;
    println!("📂 {path}: {} task(s)", tasks.len());
    show(&tasks);
    println!("Commands: add <task> | done <number> | remove <number> | show | quit");

    loop {
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim();
        let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        // Some(index) only if `rest` is a valid task number.
        let index = rest.parse::<usize>().ok().filter(|n| (1..=tasks.len()).contains(n)).map(|n| n - 1);

        match (command, index) {
            ("add", _) if !rest.is_empty() => tasks.push(Task { text: rest.to_string(), done: false }),
            ("done", Some(i)) => tasks[i].done = !tasks[i].done,
            ("remove", Some(i)) => {
                tasks.remove(i);
            }
            ("done" | "remove", None) => {
                println!("❌ No task \"{rest}\".");
                continue;
            }
            ("show", _) => {
                show(&tasks);
                continue;
            }
            ("quit", _) => break,
            _ => {
                println!("I don't understand \"{line}\".");
                continue;
            }
        }
        // Only reached after a change. Saving right away means a crash loses nothing.
        save(path, &tasks)?;
        println!("💾 Saved.");
    }
    println!("👋 Bye! Your list is in {path}.");
    Ok(())
}

fn main() -> ExitCode {
    // Words typed after the program name. `.nth(1)` skips the program name itself.
    let path = env::args().nth(1).unwrap_or("todo.txt".to_string());
    match run(&path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // `eprintln!` prints to the error output instead of the normal one.
            eprintln!("❌ {error}");
            ExitCode::FAILURE // tells the terminal that something went wrong
        }
    }
}
