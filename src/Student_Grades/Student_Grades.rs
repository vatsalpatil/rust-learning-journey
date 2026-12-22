//! # Student Grades from a CSV file (Part 16)
//!
//! Reads `grades.csv`, reports broken rows, and prints averages and rankings.
//! Run: `cargo run --bin student_grades` (or your own file: `-- my_grades.csv`)
//! New ideas in this part:
//! - Iterator chains: `.map()`, `.filter()`, `.sum()`, `.collect()`, `.zip()`.
//! - They are LAZY: nothing happens until something asks for the results.
//! - Collecting into a `Result`: one bad value makes the whole row an Err.
//! - `max_by`, `any`, `all` instead of hand-written loops.

use std::{env, fs, process};

// The sample file that lives next to this source file.
const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/Student_Grades/grades.csv");
const PASS: f64 = 50.0;

struct Student {
    name: String,
    grades: Vec<f64>,
}

impl Student {
    fn average(&self) -> f64 {
        // `.iter()` walks the grades, `.sum()` adds them. `<f64>` = the type of the total.
        // `parse_row` guarantees at least one grade, so we never divide by 0.
        self.grades.iter().sum::<f64>() / self.grades.len() as f64
    }

    // True only if EVERY grade is high enough.
    fn passed(&self) -> bool {
        self.grades.iter().all(|&grade| grade >= PASS)
    }
}

// "Asha,92,88,79" -> Student. `columns` = how many grades there should be.
fn parse_row(row: &str, columns: usize) -> Result<Student, String> {
    let mut cells = row.split(',').map(|cell| cell.trim());
    let name = cells.next().unwrap_or("").to_string();

    // The rest of the cells are grades. Each one becomes Ok(number) or Err(message).
    // Collecting into Result<Vec<_>, _> gives Ok(all numbers), or the FIRST Err.
    let grades: Vec<f64> = cells
        .map(|cell| match cell.parse::<f64>() {
            Ok(grade) if (0.0..=100.0).contains(&grade) => Ok(grade),
            _ => Err(format!("{name}: \"{cell}\" is not a grade from 0 to 100")),
        })
        .collect::<Result<_, _>>()?;

    if grades.is_empty() || grades.len() != columns {
        return Err(format!("{name}: expected {columns} grades, found {}", grades.len()));
    }
    Ok(Student { name, grades })
}

fn main() {
    let path = env::args().nth(1).unwrap_or(SAMPLE.to_string());
    let content = fs::read_to_string(&path).unwrap_or_else(|error| {
        eprintln!("❌ Can't read {path}: {error}");
        process::exit(1);
    });

    let mut lines = content.lines().filter(|line| !line.trim().is_empty());
    // The first line has the column names. `.skip(1)` jumps over "name".
    let subjects: Vec<&str> = lines.next().unwrap_or("").split(',').skip(1).map(|s| s.trim()).collect();

    let mut students = Vec::new();
    for row in lines {
        match parse_row(row, subjects.len()) {
            Ok(student) => students.push(student),
            Err(problem) => println!("⚠️  Skipped {problem}"),
        }
    }
    if students.is_empty() {
        println!("📭 No usable rows.");
        return;
    }

    // Best average first: compare b with a.
    students.sort_by(|a, b| b.average().total_cmp(&a.average()));
    println!("\n🏆 Ranking");
    for (i, s) in students.iter().enumerate() {
        println!("  {}. {:<8}{:>7.2}  {}", i + 1, s.name, s.average(), if s.passed() { "passed" } else { "failed" });
    }

    println!("\n📚 Per subject");
    for (column, subject) in subjects.iter().enumerate() {
        let total: f64 = students.iter().map(|s| s.grades[column]).sum();
        // The student with the highest grade in this column.
        let best = students.iter().max_by(|a, b| a.grades[column].total_cmp(&b.grades[column]));
        if let Some(best) = best {
            println!("  {subject:<9} average {:>5.2}, best: {} ({})", total / students.len() as f64, best.name, best.grades[column]);
        }
    }

    // A whole question in one chain: who has an average of 85 or more?
    let stars: Vec<&str> = students
        .iter()
        .filter(|s| s.average() >= 85.0)
        .map(|s| s.name.as_str())
        .collect();
    println!("\n⭐ Average 85+: {}", if stars.is_empty() { "nobody".to_string() } else { stars.join(", ") });
    println!("🎓 Passed everything: {} of {}", students.iter().filter(|s| s.passed()).count(), students.len());
}
