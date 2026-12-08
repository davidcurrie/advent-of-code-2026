const DAY: u8 = 8;

/// The seed, password start (counting from 1) and password length.
fn parse(input: &str) -> (&str, usize, usize) {
    let mut values = input.lines().map(|line| {
        line.split_once(": ").expect("line should be 'Name: value'").1
    });
    let mut next = || values.next().expect("input should have three lines");
    let seed = next();
    let start = next().parse().expect("start should be a number");
    let length = next().parse().expect("length should be a number");
    (seed, start, length)
}

fn part1(input: &str) -> String {
    let (seed, start, length) = parse(input);
    let mut text: Vec<u8> = seed.bytes().collect();

    // Positions count from 1, so position N is index N - 1.
    let end = start - 1 + length;
    let mut n = 1;
    while text.len() < end {
        let chunk: Vec<u8> = text[n - 1..2 * n - 1].iter().rev().copied().collect();
        text.extend(chunk);
        n += 1;
    }
    String::from_utf8(text[start - 1..end].to_vec()).unwrap()
}

/// The character at `position` (counting from 1) of the grown text, found
/// without building it: each added character is a copy of an earlier one, so
/// follow those copies back until the position is inside the seed.
fn char_at(seed: &[u8], mut position: usize) -> u8 {
    while position > seed.len() {
        // Chunk n ends at seed.len() + n(n+1)/2, so the chunk holding this
        // position is the smallest n with n(n+1)/2 >= `added`.
        let added = position - seed.len();
        let mut n = ((8 * added + 1).isqrt() - 1) / 2;
        if n * (n + 1) / 2 < added {
            n += 1;
        }
        // Chunk n copies positions n to 2n - 1 in reverse, and starts just
        // after seed.len() + (n-1)n/2. Its first character copies 2n - 1, its
        // second 2n - 2, and so on.
        let chunk_start = seed.len() + (n - 1) * n / 2 + 1;
        position = 2 * n - 1 - (position - chunk_start);
    }
    seed[position - 1]
}

fn part2(input: &str) -> String {
    let (seed, start, length) = parse(input);
    let start = start + 100_000_000_000_000;
    (start..start + length)
        .map(|position| char_at(seed.as_bytes(), position) as char)
        .collect()
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn char_at_matches_building_the_text() {
        // Tracing characters back should give the same password as part 1.
        let (seed, start, length) = parse(EXAMPLE);
        let traced: String = (start..start + length)
            .map(|position| char_at(seed.as_bytes(), position) as char)
            .collect();
        assert_eq!(traced, part1(EXAMPLE));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
