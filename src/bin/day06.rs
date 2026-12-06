use std::collections::{HashMap, VecDeque};

const DAY: u8 = 6;

/// Light ID -> the lights it is wired to, in both directions.
fn parse(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut wires: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.lines() {
        let (light, others) = line.split_once('-').expect("line should be ID-IDs");
        let light: usize = light.parse().unwrap();
        for other in others.split(',') {
            let other: usize = other.parse().unwrap();
            wires.entry(light).or_default().push(other);
            wires.entry(other).or_default().push(light);
        }
    }
    wires
}

fn part1(input: &str) -> usize {
    let wires = parse(input);

    // Lights on the edge of the grid have fewer than four neighbours. Work
    // inwards from all of them at once: the middle light is the one furthest
    // from any edge.
    let mut distance: HashMap<usize, usize> = HashMap::new();
    let mut queue = VecDeque::new();
    for (&light, neighbours) in &wires {
        if neighbours.len() < 4 {
            distance.insert(light, 0);
            queue.push_back(light);
        }
    }
    while let Some(light) = queue.pop_front() {
        let next = distance[&light] + 1;
        for &neighbour in &wires[&light] {
            distance.entry(neighbour).or_insert_with(|| {
                queue.push_back(neighbour);
                next
            });
        }
    }

    let (&middle, _) = distance.iter().max_by_key(|&(_, &d)| d).unwrap();
    middle
}

/// Number of wires from `start` to every light.
fn distances_from(wires: &HashMap<usize, Vec<usize>>, start: usize) -> HashMap<usize, i64> {
    let mut distance = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(light) = queue.pop_front() {
        let next = distance[&light] + 1;
        for &neighbour in &wires[&light] {
            distance.entry(neighbour).or_insert_with(|| {
                queue.push_back(neighbour);
                next
            });
        }
    }
    distance
}

/// Give every light a (column, row) position in the untangled grid, in some
/// arbitrary orientation.
///
/// Take a corner `a` as (0, 0) and a neighbouring corner `b` as (n-1, 0).
/// A light at (x, y) is `x + y` wires from `a` and `(n-1-x) + y` wires from
/// `b`, so those two distances are enough to work out x and y.
fn layout(wires: &HashMap<usize, Vec<usize>>) -> HashMap<usize, (i64, i64)> {
    let side = (wires.len() as f64).sqrt().round() as i64;
    let mut corners = wires.iter().filter(|(_, n)| n.len() == 2).map(|(&id, _)| id);
    let a = corners.next().expect("grid should have corners");
    let from_a = distances_from(wires, a);
    // The corner diagonally opposite `a` is 2(n-1) away; the other two are n-1.
    let b = corners.find(|c| from_a[c] == side - 1).unwrap();
    let from_b = distances_from(wires, b);

    wires
        .keys()
        .map(|&id| {
            let (da, db) = (from_a[&id], from_b[&id]);
            let x = (da - db + side - 1) / 2;
            let y = (da + db - (side - 1)) / 2;
            (id, (x, y))
        })
        .collect()
}

/// Position of light `target` once the grid is flipped and rotated so that
/// lights 1, 2 and 3 are at the given coordinates.
///
/// There are only eight ways the grid can face (four rotations, each with or
/// without a flip), so try each one and keep the one that fits.
fn locate(input: &str, anchors: [(i64, i64); 3], target: usize) -> (i64, i64) {
    let grid = layout(&parse(input));
    let orientations: [fn((i64, i64)) -> (i64, i64); 8] = [
        |(x, y)| (x, y),
        |(x, y)| (y, -x),
        |(x, y)| (-x, -y),
        |(x, y)| (-y, x),
        |(x, y)| (-x, y),
        |(x, y)| (y, x),
        |(x, y)| (x, -y),
        |(x, y)| (-y, -x),
    ];
    for turn in orientations {
        // Turn the grid, then shift it so that light 1 lands on its anchor.
        let (turned_1_x, turned_1_y) = turn(grid[&1]);
        let place = |id: usize| {
            let (x, y) = turn(grid[&id]);
            (anchors[0].0 + x - turned_1_x, anchors[0].1 + y - turned_1_y)
        };
        if place(2) == anchors[1] && place(3) == anchors[2] {
            return place(target);
        }
    }
    panic!("no flip or rotation puts lights 1, 2 and 3 in place");
}

fn part2(input: &str) -> String {
    let (x, y) = locate(input, [(47, 30), (29, 59), (56, 35)], 2026);
    format!("{x},{y}")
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
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(locate(EXAMPLE, [(11, 20), (10, 22), (12, 20)], 7), (12, 22));
    }
}
