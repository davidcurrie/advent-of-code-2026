const DAY: u8 = __DAY__;

fn part1(input: &str) -> usize {
    let _ = input;
    0
}

fn part2(input: &str) -> usize {
    let _ = input;
    0
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "part 2 not unlocked yet"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
