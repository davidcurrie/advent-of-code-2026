use std::collections::{BTreeMap, HashMap};

const DAY: u8 = 7;

/// Where a location is, as described by one line of the input.
enum Location<'a> {
    /// `X is at 10,20`
    At(i64, i64),
    /// `X is +1,-2 from Y`
    From { dx: i64, dy: i64, other: &'a str },
    /// `X is between Y and Z`
    Between(&'a str, &'a str),
}

fn parse_pair(text: &str) -> (i64, i64) {
    let (x, y) = text.split_once(',').expect("pair should be x,y");
    // `parse` accepts a leading `+` as well as `-`.
    (x.parse().unwrap(), y.parse().unwrap())
}

/// Every line of the input, as (name, location). A name can appear on
/// several lines, and some lines refer to names that are never defined.
fn parse(input: &str) -> Vec<(&str, Location<'_>)> {
    input
        .lines()
        .map(|line| {
            let (name, rest) = line.split_once(" is ").expect("line should contain ' is '");
            let location = if let Some(at) = rest.strip_prefix("at ") {
                let (x, y) = parse_pair(at);
                Location::At(x, y)
            } else if let Some(pair) = rest.strip_prefix("between ") {
                let (a, b) = pair.split_once(" and ").expect("between should have ' and '");
                Location::Between(a, b)
            } else {
                let (offset, other) = rest.split_once(" from ").expect("unknown location form");
                let (dx, dy) = parse_pair(offset);
                Location::From { dx, dy, other }
            };
            (name, location)
        })
        .collect()
}

/// An exact fraction, always stored in lowest terms with a positive
/// denominator. Halfway points can make fractions appear while solving.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Fraction {
    num: i128,
    den: i128,
}

impl Fraction {
    const ZERO: Fraction = Fraction { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Fraction {
        fn gcd(a: i128, b: i128) -> i128 {
            if b == 0 { a.abs() } else { gcd(b, a % b) }
        }
        let g = gcd(num, den) * den.signum();
        Fraction { num: num / g, den: den / g }
    }

    fn whole(n: i64) -> Fraction {
        Fraction::new(n as i128, 1)
    }

    fn add(self, other: Fraction) -> Fraction {
        Fraction::new(self.num * other.den + other.num * self.den, self.den * other.den)
    }

    fn sub(self, other: Fraction) -> Fraction {
        self.add(Fraction::new(-other.num, other.den))
    }

    fn mul(self, other: Fraction) -> Fraction {
        Fraction::new(self.num * other.num, self.den * other.den)
    }

    fn div(self, other: Fraction) -> Fraction {
        Fraction::new(self.num * other.den, self.den * other.num)
    }
}

/// A linear equation: the sum of `coefficient × unknown` equals `total`.
/// Unknowns are numbered, and an unknown that's missing has coefficient 0.
#[derive(Clone)]
struct Equation {
    coefficients: BTreeMap<usize, Fraction>,
    total: Fraction,
}

impl Equation {
    /// Subtract `factor` times `other` from this equation.
    fn subtract(&mut self, factor: Fraction, other: &Equation) {
        for (&unknown, &c) in &other.coefficients {
            let entry = self.coefficients.entry(unknown).or_insert(Fraction::ZERO);
            *entry = entry.sub(factor.mul(c));
        }
        self.coefficients.retain(|_, c| *c != Fraction::ZERO);
        self.total = self.total.sub(factor.mul(other.total));
    }
}

/// Turn every line into an equation for one axis (0 for x, 1 for y):
/// - `N is at x,y`             N = x
/// - `N is dx,dy from M`       N − M = dx
/// - `N is between A and B`    2N − A − B = 0
fn equations(lines: &[(&str, Location)], ids: &HashMap<&str, usize>, axis: usize) -> Vec<Equation> {
    let pick = |pair: (i64, i64)| if axis == 0 { pair.0 } else { pair.1 };
    lines
        .iter()
        .map(|(name, location)| {
            let mut coefficients = BTreeMap::new();
            let mut add = |name: &str, amount: i64| {
                let c = coefficients.entry(ids[name]).or_insert(Fraction::ZERO);
                *c = c.add(Fraction::whole(amount));
            };
            let total = match *location {
                Location::At(x, y) => {
                    add(name, 1);
                    pick((x, y))
                }
                Location::From { dx, dy, other } => {
                    add(name, 1);
                    add(other, -1);
                    pick((dx, dy))
                }
                Location::Between(a, b) => {
                    add(name, 2);
                    add(a, -1);
                    add(b, -1);
                    0
                }
            };
            coefficients.retain(|_, c| *c != Fraction::ZERO);
            Equation { coefficients, total: Fraction::whole(total) }
        })
        .collect()
}

/// Solve the equations together by Gaussian elimination, returning the value
/// of every unknown that they pin down exactly.
///
/// Each equation is added in turn. Unknowns that already lead an earlier
/// equation are eliminated from it; whatever is left then leads with its
/// first unknown, and that unknown is eliminated from all the earlier ones.
/// At the end, an equation with a single unknown gives that unknown's value.
fn solve(equations: Vec<Equation>) -> HashMap<usize, Fraction> {
    // Leading unknown -> the equation it leads, scaled so its coefficient is 1.
    let mut solved: HashMap<usize, Equation> = HashMap::new();
    for mut equation in equations {
        while let Some((&unknown, &c)) =
            equation.coefficients.iter().find(|(u, _)| solved.contains_key(u))
        {
            equation.subtract(c, &solved[&unknown]);
        }
        let Some((&lead, &c)) = equation.coefficients.iter().next() else {
            assert!(equation.total == Fraction::ZERO, "the lines contradict each other");
            continue; // this line added nothing new
        };
        let scaled = Equation {
            coefficients: equation.coefficients.iter().map(|(&u, &v)| (u, v.div(c))).collect(),
            total: equation.total.div(c),
        };
        for other in solved.values_mut() {
            if let Some(&factor) = other.coefficients.get(&lead) {
                other.subtract(factor, &scaled);
            }
        }
        solved.insert(lead, scaled);
    }
    solved
        .into_iter()
        .filter(|(_, equation)| equation.coefficients.len() == 1)
        .map(|(unknown, equation)| (unknown, equation.total))
        .collect()
}

/// The coordinates of `target`, as `x,y`.
fn locate(input: &str, target: &str) -> String {
    let lines = parse(input);
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for (name, location) in &lines {
        let others = match *location {
            Location::At(..) => vec![],
            Location::From { other, .. } => vec![other],
            Location::Between(a, b) => vec![a, b],
        };
        for n in std::iter::once(*name).chain(others) {
            let next = ids.len();
            ids.entry(n).or_insert(next);
        }
    }

    let coordinate = |axis| {
        let value = solve(equations(&lines, &ids, axis))
            .remove(&ids[target])
            .unwrap_or_else(|| panic!("{target} isn't pinned down by the input"));
        assert!(value.den == 1, "{target} isn't on a whole coordinate");
        value.num
    };
    format!("{},{}", coordinate(0), coordinate(1))
}

fn part1(input: &str) -> String {
    locate(input, "SHOVEL")
}

fn part2(input: &str) -> String {
    locate(input, "X")
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }
}
