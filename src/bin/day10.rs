use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

const DAY: u8 = 10;

/// Fewest moves for the robot at `start` to reach the shelter in its room.
///
/// Explores the whole room breadth-first, to check that the robot has the room
/// and its shelter to itself and so can't get in another robot's way.
fn moves_to_shelter(grid: &[Vec<u8>], start: (usize, usize)) -> usize {
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0)]);
    let mut shelter = None;
    while let Some(((row, col), moves)) = queue.pop_front() {
        match grid[row][col] {
            b'S' => assert!(shelter.replace(moves).is_none(), "a room has two shelters"),
            b'@' => assert!((row, col) == start, "a room has two robots"),
            _ => {}
        }
        // The grid is surrounded by crystals, so these never leave it.
        for next in [(row - 1, col), (row + 1, col), (row, col - 1), (row, col + 1)] {
            if grid[next.0][next.1] != b'#' && seen.insert(next) {
                queue.push_back((next, moves + 1));
            }
        }
    }
    shelter.expect("every room should have a shelter")
}

/// Total moves for every robot in one part of the input to reach a shelter.
fn total_moves(part: &str) -> usize {
    let grid = aoc2026::grid(part);
    let mut total = 0;
    for (row, tiles) in grid.iter().enumerate() {
        for (col, &tile) in tiles.iter().enumerate() {
            if tile == b'@' {
                total += moves_to_shelter(&grid, (row, col));
            }
        }
    }
    total
}

fn part1(input: &str) -> usize {
    input.split("\n\n").map(total_moves).product()
}

/// One robot's room, with its squares numbered from 0, where the robot starts.
struct Room {
    /// For each square, where a move up, down, left or right leads. A move
    /// into a crystal leads back to the same square.
    moves: Vec<[usize; 4]>,
    shelter: usize,
}

impl Room {
    fn new(grid: &[Vec<u8>], start: (usize, usize)) -> Room {
        let mut squares = vec![start];
        let mut ids = HashMap::from([(start, 0)]);
        let mut moves = Vec::new();
        // `squares` grows as new ones are found, until the room is covered.
        while let Some(&(row, col)) = squares.get(moves.len()) {
            let here = moves.len();
            let neighbours = [(row - 1, col), (row + 1, col), (row, col - 1), (row, col + 1)];
            moves.push(neighbours.map(|next| {
                if grid[next.0][next.1] == b'#' {
                    return here;
                }
                *ids.entry(next).or_insert_with(|| {
                    squares.push(next);
                    squares.len() - 1
                })
            }));
        }
        let shelter = squares.iter().position(|&(row, col)| grid[row][col] == b'S');
        Room { moves, shelter: shelter.expect("every room should have a shelter") }
    }
}

/// The exact number of steps two robots need to both be in their shelters,
/// from every pair of squares: `steps[a][b]`, or `None` if they never can.
///
/// Found by searching breadth-first backwards from the two shelters.
fn pair_steps(a: &Room, b: &Room) -> Vec<Vec<Option<usize>>> {
    // For each pair of squares, the pairs that lead to it in one step.
    let mut leads_here = vec![vec![Vec::new(); b.moves.len()]; a.moves.len()];
    for (from_a, moves_a) in a.moves.iter().enumerate() {
        for (from_b, moves_b) in b.moves.iter().enumerate() {
            for (&to_a, &to_b) in moves_a.iter().zip(moves_b) {
                leads_here[to_a][to_b].push((from_a, from_b));
            }
        }
    }

    let mut steps = vec![vec![None; b.moves.len()]; a.moves.len()];
    steps[a.shelter][b.shelter] = Some(0);
    let mut queue = VecDeque::from([(a.shelter, b.shelter, 0)]);
    while let Some((to_a, to_b, count)) = queue.pop_front() {
        for &(from_a, from_b) in &leads_here[to_a][to_b] {
            if steps[from_a][from_b].is_none() {
                steps[from_a][from_b] = Some(count + 1);
                queue.push_back((from_a, from_b, count + 1));
            }
        }
    }
    steps
}

/// Fewest steps, with every robot following the same instructions, for all the
/// robots in one part of the input to be in their shelters at the same time.
///
/// This is an A* search over the positions of all the robots together. The
/// robots need at least as many steps as any two of them do, so the slowest
/// pair gives an estimate of the steps left that is never too high.
fn shared_steps(part: &str) -> usize {
    let grid = aoc2026::grid(part);
    let mut rooms = Vec::new();
    for (row, tiles) in grid.iter().enumerate() {
        for (col, &tile) in tiles.iter().enumerate() {
            if tile == b'@' {
                rooms.push(Room::new(&grid, (row, col)));
            }
        }
    }

    let mut pairs = Vec::new();
    for b in 0..rooms.len() {
        for a in 0..b {
            pairs.push((a, b, pair_steps(&rooms[a], &rooms[b])));
        }
    }
    // `None` if some pair can never both be in their shelters from here.
    let estimate = |robots: &[usize]| {
        pairs
            .iter()
            .map(|(a, b, steps)| steps[robots[*a]][robots[*b]])
            .try_fold(0, |most, steps| Some(most.max(steps?)))
    };

    let start = vec![0; rooms.len()];
    let goal: Vec<usize> = rooms.iter().map(|room| room.shelter).collect();
    let mut fewest = HashMap::from([(start.clone(), 0)]);
    // Lowest estimated total first; between equals, the furthest along first.
    let mut queue = BinaryHeap::new();
    if let Some(left) = estimate(&start) {
        queue.push((Reverse(left), 0, start));
    }
    while let Some((_, steps, robots)) = queue.pop() {
        if robots == goal {
            return steps;
        }
        if steps > fewest[&robots] {
            continue; // a quicker way here has been found since
        }
        for direction in 0..4 {
            let next: Vec<usize> =
                rooms.iter().zip(&robots).map(|(room, &at)| room.moves[at][direction]).collect();
            let Some(left) = estimate(&next) else {
                continue;
            };
            if fewest.get(&next).is_none_or(|&best| steps + 1 < best) {
                fewest.insert(next.clone(), steps + 1);
                queue.push((Reverse(steps + 1 + left), steps + 1, next));
            }
        }
    }
    panic!("the robots can't all be in shelters at the same time");
}

fn part2(input: &str) -> usize {
    input.split("\n\n").map(shared_steps).product()
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 48384);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 11424);
    }
}
