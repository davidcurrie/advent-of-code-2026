const DAY: u8 = 9;

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

/// Each trace: its symbol, the two directions it connects to, and its base
/// print time. These are exactly the six ways to pick two of a tile's sides.
const TRACES: [(u8, u8, usize); 6] = [
    (b'|', UP | DOWN, 2),
    (b'-', LEFT | RIGHT, 3),
    (b'F', DOWN | RIGHT, 5),
    (b'7', DOWN | LEFT, 7),
    (b'L', UP | RIGHT, 11),
    (b'J', UP | LEFT, 13),
];

/// What we know about the connection between two neighbouring tiles.
#[derive(Clone, Copy, PartialEq)]
enum Link {
    Yes,
    No,
    Unknown,
}

/// The board can't be completed from here.
#[derive(Debug)]
struct Contradiction;

/// Each rule returns whether it worked anything out, or a contradiction.
type Progress = Result<bool, Contradiction>;

/// Union-find over tiles, tracking how many tiles are in each group.
struct Groups {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Groups {
    fn new(count: usize) -> Groups {
        Groups { parent: (0..count).collect(), size: vec![1; count] }
    }

    fn find(&mut self, tile: usize) -> usize {
        let mut root = tile;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        self.parent[tile] = root;
        root
    }

    /// Join two groups. Returns false if they were already the same group,
    /// i.e. this join closes a loop.
    fn join(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.find(a), self.find(b));
        if a == b {
            return false;
        }
        self.parent[a] = b;
        self.size[b] += self.size[a];
        true
    }
}

/// The board, as the connections between neighbouring tiles.
///
/// Tiles are numbered `row * cols + col`. Each tile owns the link to its right
/// (number `2 * tile`) and the link below it (number `2 * tile + 1`).
#[derive(Clone)]
struct Board {
    rows: usize,
    cols: usize,
    open: Vec<bool>,
    open_count: usize,
    links: Vec<Link>,
}

impl Board {
    fn parse(input: &str) -> Board {
        let grid = aoc2026::grid(input);
        let (rows, cols) = (grid.len(), grid[0].len());
        let tiles: Vec<u8> = grid.into_iter().flatten().collect();
        let open: Vec<bool> = tiles.iter().map(|&t| t != b'#').collect();
        let open_count = open.iter().filter(|&&o| o).count();

        // A link between two open tiles starts unknown; any other is a no.
        let mut board = Board { rows, cols, open, open_count, links: vec![Link::No; 2 * tiles.len()] };
        for tile in 0..tiles.len() {
            for (_, side) in board.sides(tile) {
                if let Some((link, neighbour)) = side
                    && board.open[tile]
                    && board.open[neighbour]
                {
                    board.links[link] = Link::Unknown;
                }
            }
        }

        // A known trace uses the links on its two sides and none of the others.
        for (tile, &symbol) in tiles.iter().enumerate() {
            let Some(&(_, connects, _)) = TRACES.iter().find(|t| t.0 == symbol) else {
                continue; // an obstruction or a damaged trace
            };
            for (direction, side) in board.sides(tile) {
                let value = if connects & direction != 0 { Link::Yes } else { Link::No };
                match side {
                    Some((link, _)) => {
                        board.set(link, value).expect("known traces should agree");
                    }
                    None => assert!(value == Link::No, "a known trace leads off the board"),
                }
            }
        }
        board
    }

    /// For each direction from `tile`, the link that way and the neighbour it
    /// leads to, or `None` at the edge of the board.
    fn sides(&self, tile: usize) -> [(u8, Option<(usize, usize)>); 4] {
        let (row, col) = (tile / self.cols, tile % self.cols);
        [
            (UP, (row > 0).then(|| (2 * (tile - self.cols) + 1, tile - self.cols))),
            (RIGHT, (col + 1 < self.cols).then(|| (2 * tile, tile + 1))),
            (DOWN, (row + 1 < self.rows).then(|| (2 * tile + 1, tile + self.cols))),
            (LEFT, (col > 0).then(|| (2 * (tile - 1), tile - 1))),
        ]
    }

    /// The links on all four sides of `tile`; the edge of the board is a no.
    fn links_around(&self, tile: usize) -> [Link; 4] {
        self.sides(tile).map(|(_, side)| side.map_or(Link::No, |(link, _)| self.links[link]))
    }

    /// Record what a link is. Returns whether that's new information.
    fn set(&mut self, link: usize, value: Link) -> Progress {
        match self.links[link] {
            Link::Unknown => {
                self.links[link] = value;
                Ok(true)
            }
            known if known == value => Ok(false),
            _ => Err(Contradiction),
        }
    }

    /// Every open tile uses exactly two of its links. Once two are yes, the
    /// rest are no; once only two could still be yes, they both are.
    fn two_per_tile(&mut self) -> Progress {
        let mut changed = false;
        for tile in 0..self.open.len() {
            if !self.open[tile] {
                continue;
            }
            let around = self.links_around(tile);
            let yes = around.iter().filter(|&&l| l == Link::Yes).count();
            let unknown = around.iter().filter(|&&l| l == Link::Unknown).count();
            let fill = match (yes, yes + unknown) {
                _ if yes > 2 || yes + unknown < 2 => return Err(Contradiction),
                (2, _) => Link::No,
                (_, 2) => Link::Yes,
                _ => continue,
            };
            for (_, side) in self.sides(tile) {
                if let Some((link, _)) = side
                    && self.links[link] == Link::Unknown
                {
                    changed |= self.set(link, fill)?;
                }
            }
        }
        Ok(changed)
    }

    /// The traces form one loop through every open tile, so a link can't join
    /// the two ends of a path unless that path already holds every open tile.
    fn no_small_loops(&mut self) -> Progress {
        // Group the tiles into the paths the yes links make.
        let mut paths = Groups::new(self.open.len());
        for tile in 0..self.open.len() {
            for (link, neighbour) in self.sides(tile).into_iter().filter_map(|(_, side)| side) {
                if self.links[link] == Link::Yes && link / 2 == tile && !paths.join(tile, neighbour) {
                    let path = paths.find(tile);
                    if paths.size[path] < self.open_count {
                        return Err(Contradiction); // a loop that misses some tiles
                    }
                }
            }
        }

        let mut changed = false;
        for tile in 0..self.open.len() {
            for (link, neighbour) in self.sides(tile).into_iter().filter_map(|(_, side)| side) {
                if self.links[link] != Link::Unknown || link / 2 != tile {
                    continue;
                }
                let path = paths.find(tile);
                if path == paths.find(neighbour) && paths.size[path] < self.open_count {
                    changed |= self.set(link, Link::No)?;
                }
            }
        }
        Ok(changed)
    }

    /// Apply the rules until none of them works anything more out.
    fn deduce(&mut self, single_loop: bool) -> Result<(), Contradiction> {
        while self.two_per_tile()? || (single_loop && self.no_small_loops()?) {}
        Ok(())
    }

    /// Work out every link: deduce what we can, then guess an unknown link
    /// (yes, then no) and keep the guess that leads to a solution.
    fn solve(mut self) -> Option<Board> {
        self.deduce(true).ok()?;
        let Some(link) = self.links.iter().position(|&l| l == Link::Unknown) else {
            return Some(self); // every link decided: one loop through every tile
        };
        [Link::Yes, Link::No].into_iter().find_map(|guess| {
            let mut board = self.clone();
            board.set(link, guess).ok()?;
            board.solve()
        })
    }

    /// Total print time of every tile whose two links are known. A tile's base
    /// time is multiplied by 1, plus 1 per row below the top, plus 1000 per
    /// column from the left.
    fn score(&self) -> usize {
        let mut total = 0;
        for tile in 0..self.open.len() {
            let connects = self
                .sides(tile)
                .into_iter()
                .zip(self.links_around(tile))
                .filter(|&(_, link)| link == Link::Yes)
                .fold(0, |dirs, ((direction, _), _)| dirs | direction);
            if let Some(&(_, _, base)) = TRACES.iter().find(|t| t.1 == connects) {
                let (row, col) = (tile / self.cols, tile % self.cols);
                total += base * (1 + row + 1000 * col);
            }
        }
        total
    }
}

fn part1(input: &str) -> usize {
    let mut board = Board::parse(input);
    board.deduce(false).expect("the board should be consistent");
    board.score()
}

fn part2(input: &str) -> usize {
    let board = Board::parse(input);
    board.solve().expect("the board should have a solution").score()
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "F-7
|#|
L-J";

    const EXAMPLE_2: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const EXAMPLE_3: &str = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE_1), 50104);
        assert_eq!(part1(EXAMPLE_2), 1853455);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 2663193);
        assert_eq!(part2(EXAMPLE_3), 662985);
    }
}
