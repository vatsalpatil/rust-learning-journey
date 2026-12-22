//! # Mini grep (Part 20)
//!
//! A command-line tool that finds lines containing some text, like the real `grep`.
//! Usage: `cargo run --bin mini_grep -- [-i] [-n] [-v] [-c] <text> <file>...`
//! New ideas in this part:
//! - `env::args()`: the words typed after the program name.
//! - Reading a big file line by line with `BufReader`.
//! - Normal output (`println!`) vs error output (`eprintln!`).
//! - Exit codes: how a program tells other programs what happened.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::{env, process};

const USAGE: &str = "Usage: mini_grep [options] <text> <file>...
  -i  ignore upper/lower case
  -n  show line numbers
  -v  show the lines that do NOT match
  -c  only count the lines";

// `Default` gives us a Config with every bool false and every list empty.
#[derive(Debug, Default, PartialEq)]
struct Config {
    ignore_case: bool,
    line_numbers: bool,
    invert: bool,
    count_only: bool,
    text: String,
    files: Vec<String>,
}

impl Config {
    // `impl Iterator<Item = String>` = "anything that hands out Strings". The real
    // program passes env::args(), the tests pass a simple list.
    fn parse(args: impl Iterator<Item = String>) -> Result<Config, String> {
        let mut config = Config::default();
        let mut words = Vec::new();
        let mut options_ended = false;

        for arg in args {
            if options_ended || !arg.starts_with('-') || arg == "-" {
                words.push(arg);
            } else if arg == "--" {
                options_ended = true; // so you can search for text like "-x"
            } else {
                // "-in" is the same as "-i -n", so go letter by letter.
                for letter in arg.chars().skip(1) {
                    match letter {
                        'i' => config.ignore_case = true,
                        'n' => config.line_numbers = true,
                        'v' => config.invert = true,
                        'c' => config.count_only = true,
                        _ => return Err(format!("unknown option -{letter}")),
                    }
                }
            }
        }

        if words.len() < 2 {
            return Err("I need some text and at least one file".to_string());
        }
        config.text = words.remove(0);
        config.files = words;
        if config.ignore_case {
            config.text = config.text.to_lowercase();
        }
        Ok(config)
    }

    fn matches(&self, line: &str) -> bool {
        let found = if self.ignore_case {
            line.to_lowercase().contains(&self.text)
        } else {
            line.contains(&self.text)
        };
        found != self.invert // with -v the answer is flipped
    }
}

// Searches one file and gives back how many lines matched.
fn search(config: &Config, path: &str) -> io::Result<usize> {
    // `BufReader` reads in chunks, so even a huge file never fills the memory.
    let reader = BufReader::new(File::open(path)?);
    // With several files, show which file each line came from.
    let prefix = if config.files.len() > 1 { format!("{path}:") } else { String::new() };

    let mut count = 0;
    for (i, line) in reader.lines().enumerate() {
        let line = line?; // every read can fail, so every line is a Result
        if !config.matches(&line) {
            continue;
        }
        count += 1;
        if config.count_only {
            continue;
        }
        if config.line_numbers {
            println!("{prefix}{}:{line}", i + 1);
        } else {
            println!("{prefix}{line}");
        }
    }
    if config.count_only {
        println!("{prefix}{count}");
    }
    Ok(count)
}

fn main() {
    // `.skip(1)`: the first argument is the program's own name.
    let config = Config::parse(env::args().skip(1)).unwrap_or_else(|problem| {
        eprintln!("❌ {problem}\n{USAGE}");
        process::exit(2);
    });

    let mut total = 0;
    let mut failed = false;
    for path in &config.files {
        match search(&config, path) {
            Ok(count) => total += count,
            Err(error) => {
                eprintln!("❌ {path}: {error}");
                failed = true; // but still search the other files
            }
        }
    }
    // The same codes as the real grep: 0 = found, 1 = nothing found, 2 = a problem.
    process::exit(if failed { 2 } else if total > 0 { 0 } else { 1 });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Splits "-i rust a.txt" into arguments, to keep the tests short.
    fn config(line: &str) -> Result<Config, String> {
        Config::parse(line.split_whitespace().map(|word| word.to_string()))
    }

    #[test]
    fn options_can_be_combined() {
        assert_eq!(config("-in rust a.txt"), config("-i -n rust a.txt"));
    }

    #[test]
    fn several_files() {
        assert_eq!(config("rust a.txt b.txt").unwrap().files, ["a.txt", "b.txt"]);
    }

    #[test]
    fn wrong_usage_is_refused() {
        assert!(config("").is_err());
        assert!(config("rust").is_err());
        assert!(config("-x rust a.txt").is_err());
    }

    #[test]
    fn double_dash_ends_the_options() {
        assert_eq!(config("-- -x a.txt").unwrap().text, "-x");
    }

    #[test]
    fn case_and_invert() {
        assert!(!config("RUST a").unwrap().matches("I like rust"));
        assert!(config("-i RUST a").unwrap().matches("I like rust"));
        assert!(!config("-iv RUST a").unwrap().matches("I like rust"));
    }
}
