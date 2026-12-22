//! # Unit Tests (Part 19)
//!
//! Small functions plus tests that prove they work. The same kind of tests was also
//! added to the Temperature Converter, the Banking System and Number Stats.
//! - `cargo run --bin unit_tests`  runs the small demo below
//! - `cargo test --bin unit_tests` runs the tests at the bottom
//! - `cargo test`                  runs the tests of EVERY part
//!
//! New ideas in this part:
//! - `#[test]`: marks a function as a test.
//! - `assert!`, `assert_eq!`: "this must be true / equal, or the test fails".
//! - `#[cfg(test)]`: compile this part only when testing.
//! - `#[should_panic]`, and tests that give back a `Result`.

// Divisible by 4, except whole centuries, except every fourth century.
fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: u32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 if is_leap_year(year) => Some(29),
        2 => Some(28),
        _ => None, // there is no month 13
    }
}

// "2024-02-29" -> (2024, 2, 29), or an explanation of what is wrong.
fn parse_date(text: &str) -> Result<(u32, u32, u32), String> {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts[..] else {
        return Err("use the format YYYY-MM-DD".to_string());
    };
    let number = |s: &str| s.parse::<u32>().map_err(|_| format!("\"{s}\" is not a number"));
    let (year, month, day) = (number(year)?, number(month)?, number(day)?);

    let last = days_in_month(year, month).ok_or(format!("there is no month {month}"))?;
    if day < 1 || day > last {
        return Err(format!("month {month} of {year} has {last} days, not {day}"));
    }
    Ok((year, month, day))
}

// Panics on purpose: asking for the average of nothing is a mistake in the code.
fn average(numbers: &[f64]) -> f64 {
    assert!(!numbers.is_empty(), "average of an empty list");
    numbers.iter().sum::<f64>() / numbers.len() as f64
}

fn main() {
    println!("=== 🧪 Unit Tests demo ===");
    for text in ["2024-02-29", "2023-02-29", "2024-13-01", "2024-04-31", "tomorrow", "2024-xx-01"] {
        match parse_date(text) {
            Ok((y, m, d)) => println!("  ✅ {text}: day {d} of month {m} in {y}"),
            Err(problem) => println!("  ❌ {text}: {problem}"),
        }
    }
    println!("  average of 1, 2, 6 = {}", average(&[1.0, 2.0, 6.0]));
    println!("Now run the tests: cargo test --bin unit_tests");
}

// Only compiled by `cargo test`, so it adds nothing to the real program.
#[cfg(test)]
mod tests {
    use super::*; // bring in everything from the file above, private things too

    #[test]
    fn normal_leap_years() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2023));
    }

    // The special cases are where bugs hide, so they get their own test.
    #[test]
    fn centuries_are_special() {
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
    }

    #[test]
    fn february_depends_on_the_year() {
        // assert_eq! shows both values when it fails.
        assert_eq!(days_in_month(2024, 2), Some(29));
        assert_eq!(days_in_month(2023, 2), Some(28));
    }

    #[test]
    fn months_outside_1_to_12_do_not_exist() {
        assert_eq!(days_in_month(2024, 0), None);
        assert_eq!(days_in_month(2024, 13), None);
    }

    // The 12 months of a year must add up to 365 or 366.
    #[test]
    fn a_year_has_the_right_number_of_days() {
        let days = |year| (1..=12).filter_map(|m| days_in_month(year, m)).sum::<u32>();
        assert_eq!(days(2023), 365);
        assert_eq!(days(2024), 366);
    }

    // A test may give back a Result. Then `?` works, and an Err fails the test.
    #[test]
    fn good_dates_are_accepted() -> Result<(), String> {
        assert_eq!(parse_date("2024-02-29")?, (2024, 2, 29));
        Ok(())
    }

    #[test]
    fn bad_dates_are_refused() {
        for bad in ["2023-02-29", "2024-04-31", "2024-01-00", "2024-01", "a-b-c", ""] {
            // The text after the condition is shown when the check fails.
            assert!(parse_date(bad).is_err(), "{bad} should be refused");
        }
    }

    // Never compare decimals with ==. Check that they are very close instead.
    #[test]
    fn average_of_decimals() {
        assert!((average(&[0.1, 0.2]) - 0.15).abs() < 1e-9);
    }

    // Passes only if the code panics with this message.
    #[test]
    #[should_panic(expected = "empty list")]
    fn average_of_nothing_panics() {
        average(&[]);
    }
}
