use std::collections::{BTreeSet, HashMap};

const DAY: u8 = 3;

/// Row number -> columns in that row containing a tree.
fn parse(input: &str) -> HashMap<usize, BTreeSet<usize>> {
    let mut trees: HashMap<usize, BTreeSet<usize>> = HashMap::new();
    for (row, line) in aoc2026::grid(input).iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell == b'#' {
                trees.entry(row).or_default().insert(col);
            }
        }
    }
    trees
}

/// Count squares whose four corners are all trees.
///
/// Each square is found from its top-left tree and the next corner going
/// clockwise, which is to the right and on the same row or below. With
/// `rotated` false, that corner must be on the same row (axis-aligned only).
fn count_squares(input: &str, rotated: bool) -> usize {
    let trees = parse(input);
    let has_tree = |row: Option<usize>, col: Option<usize>| match (row, col) {
        (Some(row), Some(col)) => trees.get(&row).is_some_and(|cols| cols.contains(&col)),
        _ => false,
    };

    let mut squares = 0;
    for (&row, cols) in &trees {
        for &col in cols {
            for (&row2, cols2) in &trees {
                if row2 < row || (!rotated && row2 != row) {
                    continue;
                }
                for &col2 in cols2.range(col + 1..) {
                    // Edge from the top-left corner to the top-right corner.
                    let (down, right) = (row2 - row, col2 - col);
                    // The other two corners are that edge turned 90° clockwise:
                    // `right` rows down and `down` columns to the left.
                    if has_tree(Some(row + right), col.checked_sub(down))
                        && has_tree(Some(row2 + right), col2.checked_sub(down))
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

fn part1(input: &str) -> usize {
    count_squares(input, false)
}

fn part2(input: &str) -> usize {
    count_squares(input, true)
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = ".##..
.##.#
.....
#.##.
..##.";

    const EXAMPLE_2: &str = "#####
#####
#####
#####
#####";

    const EXAMPLE_3: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_4: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 2);
        assert_eq!(part1(EXAMPLE_2), 30);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_3), 5);
        assert_eq!(part2(EXAMPLE_4), 196);
    }
}
