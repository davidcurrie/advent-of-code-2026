use std::collections::BTreeMap;

const DAY: u8 = 11;

/// What an instruction does to `acc`.
enum Operation {
    /// `acc = acc + N`
    Add(i64),
    /// `acc = N - acc`
    SubtractFrom(i64),
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::Add(n) => acc + n,
            Operation::SubtractFrom(n) => n - acc,
        }
    }
}

/// When an instruction applies.
enum Condition {
    Always,
    /// `if acc < N`
    Below(i64),
    /// `if acc > N`
    Above(i64),
}

struct Instruction {
    operation: Operation,
    condition: Condition,
}

impl Instruction {
    fn parse(line: &str) -> Instruction {
        let number = |text: &str| text.parse().unwrap_or_else(|_| panic!("bad number in: {line}"));
        let words: Vec<&str> = line.split_whitespace().collect();
        let (operation, rest) = match words[..] {
            ["acc", "=", "acc", "+", n, ref rest @ ..] => (Operation::Add(number(n)), rest),
            ["acc", "=", n, "-", "acc", ref rest @ ..] => (Operation::SubtractFrom(number(n)), rest),
            _ => panic!("unknown instruction: {line}"),
        };
        let condition = match *rest {
            [] => Condition::Always,
            ["if", "acc", "<", n] => Condition::Below(number(n)),
            ["if", "acc", ">", n] => Condition::Above(number(n)),
            _ => panic!("unknown condition: {line}"),
        };
        Instruction { operation, condition }
    }

    /// The value of `acc` after this instruction.
    fn run(&self, acc: i64) -> i64 {
        let applies = match self.condition {
            Condition::Always => true,
            Condition::Below(n) => acc < n,
            Condition::Above(n) => acc > n,
        };
        if applies { self.operation.apply(acc) } else { acc }
    }
}

fn part1(input: &str) -> i64 {
    input
        .lines()
        .map(Instruction::parse)
        .fold(2026, |acc, instruction| instruction.run(acc))
}

/// A run of values, `low` to `high` inclusive, that can each be reached from
/// `count` different inputs.
#[derive(Clone, Copy)]
struct Range {
    low: i64,
    high: i64,
    count: i64,
}

impl Range {
    /// Cut this range in two just before `boundary`, if that's inside it.
    fn split(self, boundary: Option<i64>) -> Vec<Range> {
        match boundary {
            Some(b) if self.low < b && b <= self.high => {
                vec![Range { high: b - 1, ..self }, Range { low: b, ..self }]
            }
            _ => vec![self],
        }
    }
}

/// Where the ranges end up after `instruction`.
fn run_ranges(ranges: &[Range], instruction: &Instruction) -> Vec<Range> {
    // The value at which the condition switches between true and false.
    let boundary = match instruction.condition {
        Condition::Always => None,
        Condition::Below(n) => Some(n),
        Condition::Above(n) => Some(n + 1),
    };
    let moved = ranges
        .iter()
        .flat_map(|range| range.split(boundary))
        .map(|Range { low, high, count }| {
            // The whole piece moves together, so it's enough to move its ends.
            // Subtracting from a number swaps them over.
            let (a, b) = (instruction.run(low), instruction.run(high));
            Range { low: a.min(b), high: a.max(b), count }
        });
    add_overlaps(moved)
}

/// Turn ranges that may overlap into ones that don't, adding the counts
/// together wherever several ranges cover the same values.
fn add_overlaps(ranges: impl Iterator<Item = Range>) -> Vec<Range> {
    // The count goes up where each range starts, and back down just after it ends.
    let mut changes: BTreeMap<i64, i64> = BTreeMap::new();
    for Range { low, high, count } in ranges {
        *changes.entry(low).or_default() += count;
        *changes.entry(high + 1).or_default() -= count;
    }

    // Go through the changes in order; the count is constant between them.
    let mut result = Vec::new();
    let (mut low, mut count) = (0, 0);
    for (value, change) in changes {
        if count > 0 {
            result.push(Range { low, high: value - 1, count });
        }
        low = value;
        count += change;
    }
    result
}

fn part2(input: &str) -> i64 {
    const TARGET: i64 = 2026;
    let instructions: Vec<Instruction> = input.lines().map(Instruction::parse).collect();

    // An instruction with number N brings `acc` at most |N| closer to zero, so
    // an input further out than this can never get back to the target.
    let limit = instructions
        .iter()
        .map(|instruction| match instruction.operation {
            Operation::Add(n) | Operation::SubtractFrom(n) => n.abs(),
        })
        .sum::<i64>()
        + TARGET;

    let every_input = vec![Range { low: -limit, high: limit, count: 1 }];
    instructions
        .iter()
        .fold(every_input, |ranges, instruction| run_ranges(&ranges, instruction))
        .iter()
        .find(|range| (range.low..=range.high).contains(&TARGET))
        .map_or(0, |range| range.count)
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
