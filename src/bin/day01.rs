use std::collections::HashMap;

const DAY: u8 = 1;

/// Distinct numbers in the input, ordered from least to most frequent.
fn by_frequency(input: &str) -> Vec<i64> {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for n in aoc2026::ints(input) {
        *counts.entry(n).or_default() += 1;
    }
    let mut by_freq: Vec<(i64, usize)> = counts.into_iter().collect();
    by_freq.sort_unstable_by_key(|&(n, count)| (count, n));
    by_freq.into_iter().map(|(n, _)| n).collect()
}

fn part1(input: &str) -> i64 {
    by_frequency(input).iter().rev().take(3).product()
}

fn part2(input: &str) -> i64 {
    by_frequency(input).iter().take(3).product()
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
