//! Shared helpers for Advent of Code 2026.

use std::fs;
use std::time::Instant;

/// Read `inputs/dayNN.txt`, trimming the trailing newline.
pub fn input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {path}: {e} (run scripts/new-day.sh {day})"))
        .trim_end_matches('\n')
        .to_string()
}

/// Run a solver, printing its answer and how long it took.
pub fn run<T: std::fmt::Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{label}: {answer}  ({:.2?})", start.elapsed());
}

/// Parse every signed integer found in a line, ignoring other characters.
pub fn ints(s: &str) -> Vec<i64> {
    s.split(|c: char| !(c.is_ascii_digit() || c == '-'))
        .filter_map(|t| t.parse().ok())
        .collect()
}

/// Turn the input into a grid of bytes, one row per line.
pub fn grid(s: &str) -> Vec<Vec<u8>> {
    s.lines().map(|l| l.bytes().collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_parses_mixed_text() {
        assert_eq!(ints("x=12, y=-3 -> 7"), vec![12, -3, 7]);
    }
}
