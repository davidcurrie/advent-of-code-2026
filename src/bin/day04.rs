const DAY: u8 = 4;

/// Can a pattern of length `len`, repeated (and truncated at the end), match
/// `row`? Positions that are `len` apart must hold the same pattern
/// character, so within each such group the known (non-`?`) characters must
/// all agree. Any `?`-only group can be filled with any colour.
fn has_period(row: &[u8], len: usize) -> bool {
    (0..len).all(|start| {
        let mut known = row[start..].iter().step_by(len).filter(|&&c| c != b'?');
        match known.next() {
            Some(first) => known.all(|c| c == first),
            None => true,
        }
    })
}

/// Length of the shortest pattern of colours that, repeated, matches `row`.
fn shortest_pattern(row: &[u8]) -> usize {
    (1..=row.len())
        .find(|&len| has_period(row, len))
        .expect("a pattern as long as the row always matches")
}

fn part1(input: &str) -> usize {
    input.lines().map(|row| shortest_pattern(row.as_bytes())).sum()
}

fn part2(input: &str) -> usize {
    let joined: Vec<u8> = input.lines().flat_map(str::bytes).collect();
    shortest_pattern(&joined)
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 16);
    }
}
