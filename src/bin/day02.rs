use std::collections::HashMap;

const DAY: u8 = 2;

const COLOURS: &str = "roygbv";

/// Map each ordered pair of colours to the distance from the first to the
/// second, moving forwards through `COLOURS` and wrapping around at the end.
/// A colour to itself is a full lap, not zero.
fn distances() -> HashMap<(char, char), usize> {
    let colours: Vec<char> = COLOURS.chars().collect();
    let n = colours.len();
    let mut map = HashMap::new();
    for (i, &from) in colours.iter().enumerate() {
        for (j, &to) in colours.iter().enumerate() {
            map.insert((from, to), (j + n - i - 1) % n + 1);
        }
    }
    map
}

fn part1(input: &str) -> usize {
    let distances = distances();
    let mut previous = 'r';
    let mut total = 0;
    for c in input.trim().chars() {
        total += distances[&(previous, c)];
        previous = c;
    }
    total
}

fn part2(input: &str) -> usize {
    let distances = distances();
    let mut remaining: HashMap<char, usize> = HashMap::new();
    for c in input.trim().chars() {
        *remaining.entry(c).or_default() += 1;
    }

    let mut previous = 'r';
    let mut total = 0;
    // Each target is a different distance from `previous`, so the maximum is unique.
    while let Some(next) = remaining
        .iter()
        .filter(|&(_, &count)| count > 0)
        .map(|(&c, _)| c)
        .max_by_key(|&c| distances[&(previous, c)])
    {
        total += distances[&(previous, next)];
        *remaining.get_mut(&next).unwrap() -= 1;
        previous = next;
    }
    total
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_wrap_forwards() {
        let d = distances();
        assert_eq!(d[&('r', 'o')], 1);
        assert_eq!(d[&('r', 'y')], 2);
        assert_eq!(d[&('g', 'v')], 2);
        assert_eq!(d[&('v', 'r')], 1);
        assert_eq!(d[&('v', 'o')], 2);
        assert_eq!(d[&('r', 'r')], 6);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
