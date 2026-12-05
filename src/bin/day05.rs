use std::collections::HashSet;

const DAY: u8 = 5;

/// A calculator button, parsed once from text such as `[*9]` or `[1->9]`.
enum Button {
    /// Append the digits of `value`; `shift` is 10 to the power of how many
    /// digits there are.
    Append { value: usize, shift: usize },
    Multiply(usize),
    Divide(usize),
    Replace { from: String, to: String },
    Oct,
    Backspace,
}

impl Button {
    fn parse(text: &str) -> Button {
        let label = text
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .unwrap_or_else(|| panic!("bad button {text}"));
        let number = |s: &str| -> usize { s.parse().unwrap_or_else(|_| panic!("bad button {text}")) };

        if label == "oct" {
            Button::Oct
        } else if label == "bksp" {
            Button::Backspace
        } else if let Some(n) = label.strip_prefix('*') {
            Button::Multiply(number(n))
        } else if let Some(n) = label.strip_prefix('/') {
            Button::Divide(number(n))
        } else if let Some((from, to)) = label.split_once("->") {
            Button::Replace { from: from.to_string(), to: to.to_string() }
        } else {
            Button::Append { value: number(label), shift: 10usize.pow(label.len() as u32) }
        }
    }

    /// The displayed value after pressing this button.
    fn press(&self, value: usize) -> usize {
        match self {
            // Appending to 0 gives just the appended digits, as required.
            Button::Append { value: digits, shift } => value * shift + digits,
            Button::Multiply(n) => value * n,
            Button::Divide(n) => value / n,
            Button::Replace { from, to } => value.to_string().replace(from, to).parse().unwrap(),
            Button::Oct => {
                // Read the octal digits back as a decimal number.
                let (mut rest, mut result, mut place) = (value, 0, 1);
                while rest > 0 {
                    result += (rest % 8) * place;
                    place *= 10;
                    rest /= 8;
                }
                result
            }
            Button::Backspace => value / 10,
        }
    }
}

/// Every distinct value reachable from 0 in at most `max_presses` presses,
/// where any button can be pressed any number of times, in any order. A press
/// that would make the value bigger than `max_value` does nothing.
fn reachable(input: &str, max_presses: usize, max_value: usize) -> HashSet<usize> {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        if frontier.is_empty() {
            break; // nothing new can be reached
        }
        frontier = frontier
            .iter()
            .flat_map(|&value| buttons.iter().map(move |b| b.press(value)))
            .filter(|&value| value <= max_value && seen.insert(value))
            .collect();
    }
    seen
}

fn part1(input: &str) -> usize {
    reachable(input, 3, usize::MAX).into_iter().sum()
}

fn part2(input: &str) -> usize {
    // Any number of presses, but the display only has four digits.
    reachable(input, usize::MAX, 9999).into_iter().sum()
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
