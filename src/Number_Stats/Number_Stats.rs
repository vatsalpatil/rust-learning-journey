//! # Number Stats: a mini pandas `describe()` in Rust (Part 6)
//!
//! Type in some numbers, then see their count, mean, standard deviation, min,
//! quartiles and max, plus a text histogram.
//!
//! ## New Rust ideas in this part
//! - `Vec<f64>` in depth: `.push()`, `.remove()`, `.clear()`, `.len()`, `.extend_from_slice()`.
//! - Slices `&[f64]`: letting a function LOOK at a list without taking it.
//! - `for &n in numbers`: looping over borrowed items.
//! - `Option<f64>` as an honest answer: "an empty list has no average".
//! - `?` on an `Option`: "if there's nothing, stop here and give back None".
//! - `.to_vec()` + `.sort_by(...)`: sort a COPY, keep the original order.
//! - `as`: converting between number types (`usize` to `f64` and back).
//!
//! The maths is written out with plain loops on purpose, so you can see every step.
//! The README shows the shorter iterator versions.

use std::io;

// How many bars the histogram has, and how long the longest bar may be.
const BINS: usize = 5;
const MAX_BAR: usize = 30;

// Ready-made data (daily temperatures in °C) so you can try the program quickly.
const SAMPLE: [f64; 12] = [
    31.5, 29.0, 33.2, 30.1, 28.4, 35.0, 30.8, 29.9, 32.3, 30.5, 27.6, 41.2,
];

// ===========================================================================
// INPUT HELPERS
// ===========================================================================

// The same helper as in the earlier parts.
fn read_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

// Reads ONE line with many numbers, like "12 7.5 30", and adds them to the list.
// `&mut Vec<f64>` = "lend me your list, and let me change it". We need the Vec
// itself here (not a slice), because only a Vec can GROW.
fn add_numbers(numbers: &mut Vec<f64>) {
    println!("Type numbers separated by spaces:");
    let line = read_input();

    // `.split_whitespace()` cuts the text at spaces: "12 7.5" gives "12", "7.5".
    // Python: `for word in line.split():`
    for word in line.split_whitespace() {
        match word.parse::<f64>() {
            // Surprise: the texts "inf" and "NaN" (not a number) ARE valid f64s!
            // One of them would ruin every result, so `.is_finite()` keeps them out.
            Ok(number) if number.is_finite() => numbers.push(number),
            _ => println!("⚠️  Skipped \"{word}\": not a usable number."),
        }
    }
    println!("✅ The list now has {} number(s).", numbers.len());
}

// Removes one number by its position on screen (1, 2, 3...).
fn remove_number(numbers: &mut Vec<f64>) {
    show_numbers(numbers);
    if numbers.is_empty() {
        return; // nothing to remove
    }
    println!("Remove which position?");
    match read_input().parse::<usize>() {
        // `.remove(i)` PANICS (crashes) if `i` doesn't exist, so check the range first.
        // `(1..=len).contains(&p)` asks "is p between 1 and len?".
        Ok(position) if (1..=numbers.len()).contains(&position) => {
            // `.remove()` takes the item out, shifts the later ones left,
            // and gives the removed item back. Python: `numbers.pop(i)`.
            let removed = numbers.remove(position - 1);
            println!("🗑️  Removed {removed}.");
        }
        _ => println!("❌ No such position."),
    }
}

// ===========================================================================
// STATISTICS
// ---------------------------------------------------------------------------
// Every function takes `&[f64]`, a SLICE: a read-only view of some f64s in a
// row. It works for a Vec AND for an array, and the caller keeps the list.
//
// Every function gives back `Option<f64>`:
//   Some(value) = here is the answer
//   None        = there is no answer (for example, the list is empty)
// ===========================================================================

fn mean(numbers: &[f64]) -> Option<f64> {
    if numbers.is_empty() {
        return None; // dividing by 0 items would give NaN, a silent wrong answer
    }
    let mut total = 0.0;
    // `numbers` is borrowed, so the loop gives borrowed items (`&f64`).
    // Writing `&n` unwraps each borrow, so `n` is a plain f64.
    for &n in numbers {
        total += n;
    }
    // `.len()` is a `usize`. Rust never mixes number types, so convert it: `as f64`.
    Some(total / numbers.len() as f64)
}

// Sample standard deviation: how far the numbers typically are from the mean.
// Divides by (count - 1), exactly like pandas does by default.
fn std_dev(numbers: &[f64]) -> Option<f64> {
    if numbers.len() < 2 {
        return None; // one number has no spread
    }
    // `?` on an Option: if `mean` gives Some(x), take the x out.
    // If it gives None, leave THIS function right now and give back None too.
    let average = mean(numbers)?;

    let mut squares = 0.0;
    for &n in numbers {
        // Square each distance, so that -3 and +3 don't cancel each other out.
        squares += (n - average).powi(2); // `.powi(2)` = to the power of 2
    }
    Some((squares / (numbers.len() - 1) as f64).sqrt())
}

// Gives back a sorted COPY. The user's own list keeps its order.
fn sorted_copy(numbers: &[f64]) -> Vec<f64> {
    let mut copy = numbers.to_vec(); // a new Vec with the same values
    // Plain `.sort()` doesn't compile for f64, because NaN can't be ordered.
    // So we say HOW to compare two items `a` and `b`: with `total_cmp`.
    copy.sort_by(|a, b| a.total_cmp(b));
    copy
}

// The value below which a fraction of the data lies: 0.5 = median, 0.25 = 25%.
// IMPORTANT: `sorted` must already be sorted.
fn percentile(sorted: &[f64], fraction: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    // The exact position, which can fall BETWEEN two items (for example 2.75).
    let position = fraction * (sorted.len() - 1) as f64;
    let below = position.floor() as usize; // 2.75 -> 2
    let above = position.ceil() as usize; //  2.75 -> 3
    let weight = position - position.floor(); // 2.75 -> 0.75, how far along we are

    Some(sorted[below] + (sorted[above] - sorted[below]) * weight)
}

// ===========================================================================
// OUTPUT
// ===========================================================================

fn show_numbers(numbers: &[f64]) {
    if numbers.is_empty() {
        println!("📭 The list is empty.");
        return;
    }
    for (i, n) in numbers.iter().enumerate() {
        println!("  {:>3}. {n}", i + 1);
    }
}

// Prints one row of the table. Handles both cases of the Option in ONE place.
fn print_row(label: &str, value: Option<f64>) {
    match value {
        Some(v) => println!("  {label:<6}{v:>12.2}"),
        None => println!("  {label:<6}{:>12}", "-"),
    }
}

fn describe(numbers: &[f64]) {
    let sorted = sorted_copy(numbers);

    println!("📊 Summary");
    println!("  {:<6}{:>12}", "count", numbers.len());
    print_row("mean", mean(numbers));
    print_row("std", std_dev(numbers));
    // In a sorted list the smallest is first and the largest is last.
    // `.first()` gives an Option too: Some(&item), or None for an empty list.
    // `.copied()` turns Option<&f64> into Option<f64>.
    print_row("min", sorted.first().copied());
    print_row("25%", percentile(&sorted, 0.25));
    print_row("50%", percentile(&sorted, 0.50)); // the median
    print_row("75%", percentile(&sorted, 0.75));
    print_row("max", sorted.last().copied());
}

fn histogram(numbers: &[f64]) {
    let sorted = sorted_copy(numbers);

    // `let ... else`: if BOTH are Some, unpack them. Otherwise run the else block,
    // which must leave the function.
    let (Some(&min), Some(&max)) = (sorted.first(), sorted.last()) else {
        println!("📭 The list is empty.");
        return;
    };
    if min == max {
        println!("All {} number(s) are {min}, so there's nothing to spread out.", numbers.len());
        return; // the bin width would be 0, and we can't divide by 0
    }

    let width = (max - min) / BINS as f64;
    // An array of 5 counters, all starting at 0. `[0; BINS]` = "0, repeated BINS times".
    let mut counts = [0; BINS];

    for &n in numbers {
        // Which bin does `n` fall in? `as usize` cuts off the decimals: 2.9 -> 2.
        let bin = ((n - min) / width) as usize;
        // The largest number lands exactly on the end (bin 5), but the last index
        // is 4. `.min(BINS - 1)` pulls it back into the last bin.
        counts[bin.min(BINS - 1)] += 1;
    }

    // Scale the bars so the fullest bin is at most MAX_BAR characters long.
    let mut fullest = 0;
    for &count in &counts {
        if count > fullest {
            fullest = count;
        }
    }
    let scale = (MAX_BAR as f64 / fullest as f64).min(1.0);

    println!("📈 Histogram");
    for (i, &count) in counts.iter().enumerate() {
        let from = min + width * i as f64;
        // `.ceil()` rounds up, so a bin with 1 item never shows an empty bar.
        let length = (count as f64 * scale).ceil() as usize;
        // `.repeat(3)` makes "███". Python: "█" * 3
        println!("  {from:>9.2} to {:>9.2} | {} {count}", from + width, "█".repeat(length));
    }
}

// ===========================================================================
// MAIN
// ===========================================================================

fn main() {
    println!("=== 📊 Number Stats ===");

    // One growable list. `main` OWNS it and lends it to the functions:
    //   `&mut numbers` when a function must change it,
    //   `&numbers`     when a function only looks at it.
    let mut numbers: Vec<f64> = Vec::new();

    loop {
        println!("\nChoose an option ({} number(s) in the list):", numbers.len());
        println!("  1) Add numbers");
        println!("  2) Add sample data (temperatures)");
        println!("  3) Show the list");
        println!("  4) Remove a number");
        println!("  5) Summary (describe)");
        println!("  6) Histogram");
        println!("  7) Clear the list");
        println!("  8) Exit");
        println!("Enter the choice:");

        match read_input().as_str() {
            "1" => add_numbers(&mut numbers),
            "2" => {
                // Adds a whole list at once. Python: `numbers.extend(SAMPLE)`
                numbers.extend_from_slice(&SAMPLE);
                println!("✅ Added {} temperatures.", SAMPLE.len());
            }
            "3" => show_numbers(&numbers),
            "4" => remove_number(&mut numbers),
            "5" => describe(&numbers),
            "6" => histogram(&numbers),
            "7" => {
                numbers.clear(); // removes every item, the Vec itself stays usable
                println!("🧹 List cleared.");
            }
            "8" => {
                println!("👋 Goodbye!");
                break;
            }
            _ => println!("Please type a number from 1 to 8."),
        }
    }
}

// ===========================================================================
// TESTS, added in Part 19. Run: cargo test --bin number_stats
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_list_has_no_statistics() {
        assert_eq!(mean(&[]), None);
        assert_eq!(std_dev(&[1.0]), None); // one number has no spread
        assert_eq!(percentile(&[], 0.5), None);
    }

    #[test]
    fn mean_and_std() {
        assert_eq!(mean(&[2.0, 4.0, 6.0]), Some(4.0));
        assert_eq!(std_dev(&[2.0, 4.0, 6.0]), Some(2.0));
    }

    #[test]
    fn the_median_can_fall_between_two_numbers() {
        assert_eq!(percentile(&[1.0, 2.0, 3.0, 4.0], 0.5), Some(2.5));
    }

    #[test]
    fn sorting_leaves_the_original_alone() {
        let numbers = [3.0, 1.0, 2.0];
        assert_eq!(sorted_copy(&numbers), [1.0, 2.0, 3.0]);
        assert_eq!(numbers, [3.0, 1.0, 2.0]);
    }
}
