use std::str::FromStr;

use aoc2026::read_file;

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Debug)]
enum Tile {
    Blocked = b'#',
    Damaged = b'.',
    NS = b'|',
    EW = b'-',
    NW = b'J',
    NE = b'L',
    SW = b'7',
    SE = b'F',
}

impl TryFrom<u8> for Tile {
    type Error = String;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'#' => Tile::Blocked,
            b'.' => Tile::Damaged,
            b'|' => Tile::NS,
            b'-' => Tile::EW,
            b'J' => Tile::NW,
            b'L' => Tile::NE,
            b'7' => Tile::SW,
            b'F' => Tile::SE,
            _ => return Err(format!("unknown char: {}", value)),
        })
    }
}

impl Tile {
    const TRACES: [Self; 6] = [Self::NS, Self::EW, Self::NE, Self::NW, Self::SE, Self::SW];
    fn connects(self, d: Direction) -> Option<bool> {
        use Direction::{E, N, S, W};
        use Tile::*;
        match self {
            Blocked => Some(false),
            Damaged => None,
            NS => Some(matches!(d, N | S)),
            EW => Some(matches!(d, E | W)),
            NE => Some(matches!(d, N | E)),
            NW => Some(matches!(d, N | W)),
            SE => Some(matches!(d, S | E)),
            SW => Some(matches!(d, S | W)),
        }
    }

    fn cost(self) -> usize {
        use Tile::*;
        match self {
            Blocked => 0,
            Damaged => 0,
            NS => 2,
            EW => 3,
            SE => 5,
            SW => 7,
            NE => 11,
            NW => 13,
        }
    }

    fn exit(self, start: Direction) -> Option<Direction> {
        if self.connects(start) != Some(true) {
            return None;
        }
        Direction::ALL
            .into_iter()
            .find(|&d| d != start && self.connects(d) == Some(true))
    }
}

struct Mainboard {
    data: Vec<Vec<Tile>>,
    non_blocked: usize,
}

impl FromStr for Mainboard {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut data = vec![];
        let mut non_blocked = 0;

        for line in s.lines() {
            let row = line
                .bytes()
                .map(Tile::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            non_blocked += row.iter().filter(|&t| t != &Tile::Blocked).count();
            data.push(row);
        }

        Ok(Self { data, non_blocked })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Direction {
    N,
    S,
    E,
    W,
}

impl Direction {
    const ALL: [Self; 4] = [Self::N, Self::S, Self::E, Self::W];

    fn delta(self) -> (isize, isize) {
        match self {
            Self::N => (0, -1),
            Self::S => (0, 1),
            Self::E => (1, 0),
            Self::W => (-1, 0),
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::N => Self::S,
            Self::S => Self::N,
            Self::E => Self::W,
            Self::W => Self::E,
        }
    }
}

impl Mainboard {
    fn get_tile(&self, x: usize, y: usize) -> Option<Tile> {
        self.data.get(y)?.get(x).copied()
    }

    fn set_tile(&mut self, x: usize, y: usize, t: Tile) {
        self.data.get_mut(y).unwrap()[x] = t;
    }

    fn neighbour(&self, x0: usize, y0: usize, d: Direction) -> Option<Tile> {
        let (dx, dy) = d.delta();
        let x1 = x0.checked_add_signed(dx)?;
        let y1 = y0.checked_add_signed(dy)?;
        self.get_tile(x1, y1)
    }

    fn neighbours(&self, x0: usize, y0: usize) -> impl Iterator<Item = (Direction, Tile)> {
        Direction::ALL
            .into_iter()
            .map(move |d| (d, self.neighbour(x0, y0, d).unwrap_or(Tile::Blocked)))
    }

    fn try_connect(&self, x: usize, y: usize, full: bool) -> Option<Tile> {
        if self.get_tile(x, y).is_some_and(|t| t != Tile::Damaged) {
            return None;
        }
        let ns = self.neighbours(x, y).collect::<Vec<_>>();

        // We want to find possible traces to fix x,y
        // Check each possiblity against all the neighbours
        // If we have exactly one trace that can fit, use that
        let mut options = Tile::TRACES
            .into_iter()
            .filter(|t| {
                // For each neighbour, ensure that t can connect in that direction
                // and that it can connect back to us
                ns.iter().all(|(d, n)| {
                    let c1 = t.connects(*d);
                    let c2 = n.connects(d.opposite());
                    c1 == c2 || c2.is_none()
                })
            })
            .collect::<Vec<_>>();

        if options.len() > 1 && full {
            options.retain(|t| {
                let next_dirs = Direction::ALL
                    .into_iter()
                    .filter(|&d| t.connects(d).unwrap_or(false));

                let next_endpoints = next_dirs
                    .map(|d| self.follow_trace(x, y, d))
                    .collect::<Vec<_>>();
                assert_eq!(next_endpoints.len(), 2);
                let (p1, s1) = next_endpoints[0];
                let (p2, s2) = next_endpoints[1];

                if p1 != p2 {
                    true
                } else if p1 == p2 {
                    if s1 + s2 < self.non_blocked {
                        false
                    } else {
                        true
                    }
                } else {
                    false
                }
            })
        }

        match options.as_slice() {
            [] => panic!("shouldn't be here"),
            [t] => Some(*t),
            _ => None,
        }
    }

    fn height(&self) -> usize {
        self.data.len()
    }

    fn width(&self) -> usize {
        self.data[0].len()
    }

    fn repair(&mut self, full: bool) {
        let mut changed = true;
        while changed {
            changed = false;

            for x in 0..self.width() {
                for y in 0..self.height() {
                    if let Some(tile) = self.try_connect(x, y, full) {
                        changed = true;
                        self.set_tile(x, y, tile);
                    }
                }
            }
        }
    }

    fn follow_trace(
        &self,
        mut x: usize,
        mut y: usize,
        mut d: Direction,
    ) -> ((usize, usize), usize) {
        let mut steps = 0;
        loop {
            let (dx, dy) = d.delta();
            x = x.checked_add_signed(dx).expect("valid pos");
            y = y.checked_add_signed(dy).expect("valid pos");
            steps += 1;
            let t = self.get_tile(x, y).expect("valid tile");
            if t == Tile::Damaged {
                return ((x, y), steps);
            }
            d = t.exit(d.opposite()).expect("valid exit");
        }
    }

    fn print_cost(&self) -> usize {
        let mut cost = 0;
        for x in 0..self.width() {
            for y in 0..self.height() {
                if let Some(tile) = self.get_tile(x, y) {
                    cost += tile.cost() * (1 + x * 1000 + y);
                }
            }
        }
        cost
    }
}

fn part1(input: &str) -> usize {
    let mut m: Mainboard = input.parse().expect("valid input");
    m.repair(false);
    m.print_cost()
}

fn part2(input: &str) -> usize {
    let mut m: Mainboard = input.parse().expect("valid input");
    m.repair(true);
    m.print_cost()
}

fn main() {
    let input = read_file("day09-data.txt");
    let input = input.trim();

    let part = std::env::args().nth(1);
    let part = part.as_deref();

    if part.is_none() || part == Some("1") {
        println!("{}", part1(input));
    }
    if part.is_none() || part == Some("2") {
        println!("{}", part2(input));
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    const SAMPLE1: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const SAMPLE2: &str = "F-7
|#|
L-J";

    const SAMPLE3: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[rstest]
    #[case(SAMPLE1, 6, 6)]
    #[case(SAMPLE2, 3, 3)]
    #[case(SAMPLE3, 10, 10)]
    #[case("F--7\r\nL--J\r\n", 4, 2)]
    fn test_mainboard_parse(#[case] input: &str, #[case] width: usize, #[case] height: usize) {
        let board: Mainboard = input.parse().unwrap();

        assert_eq!(board.data.len(), height);
        for row in &board.data {
            assert_eq!(row.len(), width);
        }
    }

    #[rstest]
    #[case(SAMPLE1, 3, 0, Tile::Blocked)]
    #[case(SAMPLE1, 0, 3, Tile::NE)]
    #[case(SAMPLE1, 4, 2, Tile::SE)]
    #[case(SAMPLE1, 5, 5, Tile::Damaged)]
    #[case(SAMPLE2, 1, 0, Tile::EW)]
    #[case(SAMPLE2, 0, 1, Tile::NS)]
    #[case(SAMPLE2, 2, 0, Tile::SW)]
    #[case(SAMPLE2, 1, 1, Tile::Blocked)]
    #[case(SAMPLE3, 9, 3, Tile::NW)]
    #[case(SAMPLE3, 3, 6, Tile::Blocked)]
    #[case(SAMPLE3, 8, 8, Tile::EW)]
    fn test_mainboard_get_tile(
        #[case] input: &str,
        #[case] x: usize,
        #[case] y: usize,
        #[case] expected: Tile,
    ) {
        let board: Mainboard = input.parse().unwrap();
        assert_eq!(board.get_tile(x, y), Some(expected));
    }

    #[test]
    fn test_mainboard_get_tile_bounds() {
        let board: Mainboard = "F--7\nL--J\n".parse().unwrap();

        assert_eq!(board.get_tile(3, 1), Some(Tile::NW));
        assert_eq!(board.get_tile(4, 1), None);
        assert_eq!(board.get_tile(3, 2), None);
    }

    use Tile::{Blocked, Damaged, EW, NE, NS, NW, SE, SW};

    #[rstest]
    #[case::vertical(NS, Direction::N, Direction::S)]
    #[case::horizontal(EW, Direction::E, Direction::W)]
    #[case::north_west(NW, Direction::N, Direction::W)]
    #[case::north_east(NE, Direction::N, Direction::E)]
    #[case::south_west(SW, Direction::S, Direction::W)]
    #[case::south_east(SE, Direction::S, Direction::E)]
    fn test_tile_exit_both_ways(#[case] tile: Tile, #[case] a: Direction, #[case] b: Direction) {
        assert_eq!(tile.exit(a), Some(b));
        assert_eq!(tile.exit(b), Some(a));
        for d in Direction::ALL {
            if tile.connects(d) == Some(false) {
                assert!(tile.exit(d).is_none(), "{tile:?} has no entrance on {d:?}");
            }
        }
    }

    #[rstest]
    #[case::blocked(Blocked)]
    #[case::damaged(Damaged)]
    fn test_tile_exit_no_trace(#[case] tile: Tile) {
        for direction in Direction::ALL {
            assert!(tile.exit(direction).is_none());
        }
    }

    #[test]
    fn test_follow_trace_two_paths_to_same_gap() {
        let board: Mainboard = "F-7\nL..".parse().unwrap();

        assert_eq!(board.follow_trace(1, 1, Direction::W), ((2, 1), 5));
        assert_eq!(board.follow_trace(1, 1, Direction::E), ((2, 1), 1));
    }

    #[test]
    fn test_follow_trace_stops_at_first_gap() {
        let board: Mainboard = ".....\n..|..\n.....\n..|..\n.....".parse().unwrap();

        assert_eq!(board.follow_trace(2, 2, Direction::N), ((2, 0), 2));
        assert_eq!(board.follow_trace(2, 2, Direction::S), ((2, 4), 2));
        assert_eq!(board.follow_trace(2, 0, Direction::S), ((2, 2), 2));
    }

    #[rstest]
    #[case::clockwise(Direction::E)]
    #[case::counterclockwise(Direction::S)]
    fn test_follow_trace_returns_to_start(#[case] direction: Direction) {
        let mut board: Mainboard = SAMPLE2.parse().unwrap();
        board.set_tile(0, 0, Damaged);

        assert_eq!(board.follow_trace(0, 0, direction), ((0, 0), 8));
    }

    #[test]
    fn test_direction_opposite() {
        use Direction::{E, N, S, W};

        assert!(matches!(N.opposite(), S));
        assert!(matches!(S.opposite(), N));
        assert!(matches!(E.opposite(), W));
        assert!(matches!(W.opposite(), E));
    }

    #[rstest]
    #[case::blocked(Blocked, [Some(false); 4])]
    #[case::damaged(Damaged, [None; 4])]
    #[case::vertical(NS, [true, true, false, false].map(Some))]
    #[case::horizontal(EW, [false, false, true, true].map(Some))]
    #[case::north_west(NW, [true, false, false, true].map(Some))]
    #[case::north_east(NE, [true, false, true, false].map(Some))]
    #[case::south_west(SW, [false, true, false, true].map(Some))]
    #[case::south_east(SE, [false, true, true, false].map(Some))]
    fn test_tile_connects(#[case] tile: Tile, #[case] expected: [Option<bool>; 4]) {
        use Direction::{E, N, S, W};

        assert_eq!([N, S, E, W].map(|d| tile.connects(d)), expected);
    }

    #[rstest]
    // Expected tiles in north, south, east, west order.
    #[case::interior(".F.\n-.|\n.L.", 1, 1, [SE, NE, NS, EW])]
    #[case::top_left(SAMPLE2, 0, 0, [Blocked, NS, EW, Blocked])]
    #[case::bottom_right(SAMPLE2, 2, 2, [NS, Blocked, Blocked, EW])]
    #[case::top_edge(SAMPLE2, 1, 0, [Blocked, Blocked, SW, SE])]
    #[case::right_edge(SAMPLE2, 2, 1, [SW, NW, Blocked, Blocked])]
    #[case::damaged(SAMPLE1, 0, 1, [Damaged, SE, Damaged, Blocked])]
    #[case::single_tile(".", 0, 0, [Blocked; 4])]
    fn test_mainboard_neighbours(
        #[case] input: &str,
        #[case] x: usize,
        #[case] y: usize,
        #[case] expected: [Tile; 4],
    ) {
        let board: Mainboard = input.parse().unwrap();
        let mut actual = [None; 4];
        for (direction, tile) in board.neighbours(x, y) {
            let index = match direction {
                Direction::N => 0,
                Direction::S => 1,
                Direction::E => 2,
                Direction::W => 3,
            };
            assert!(actual[index].replace(tile).is_none(), "duplicate direction");
        }
        assert_eq!(actual, expected.map(Some));
    }

    #[rstest]
    #[case::top_left(SAMPLE1, 0, 0, Some(SE))]
    #[case::bottom_left(SAMPLE1, 0, 5, Some(NE))]
    #[case::bottom_right(SAMPLE1, 5, 5, Some(NW))]
    #[case::edge_and_obstruction(SAMPLE1, 2, 0, Some(SW))]
    #[case::two_neighbours_face_away(SAMPLE1, 3, 2, Some(NW))]
    #[case::two_neighbours_face_in(SAMPLE3, 3, 2, Some(NS))]
    #[case::all_unknown(SAMPLE1, 1, 1, None)]
    #[case::already_connected(SAMPLE2, 0, 0, None)]
    #[case::blocked(SAMPLE2, 1, 1, None)]
    fn test_mainboard_try_connect(
        #[case] input: &str,
        #[case] x: usize,
        #[case] y: usize,
        #[case] expected: Option<Tile>,
    ) {
        let board: Mainboard = input.parse().unwrap();
        assert_eq!(board.try_connect(x, y, false), expected);
    }

    #[test]
    fn test_mainboard_try_connect_after_repairs() {
        let mut board: Mainboard = SAMPLE1.parse().unwrap();

        board.set_tile(0, 0, SE);
        assert_eq!(board.try_connect(1, 0, false), None);

        board.set_tile(2, 0, SW);
        assert_eq!(board.try_connect(1, 0, false), Some(EW));

        board.set_tile(1, 0, EW);
        assert_eq!(board.try_connect(1, 0, false), None);
    }

    #[test]
    #[should_panic]
    fn test_mainboard_try_connect_impossible_tile() {
        let board: Mainboard = "###\n#.#\n###".parse().unwrap();
        board.try_connect(1, 1, false);
    }

    #[test]
    fn test_mainboard_set_tile_repairs_only_selected_tiles() {
        let mut board: Mainboard = "F.7\n.#|\nL-.".parse().unwrap();

        board.set_tile(1, 0, Tile::EW);
        board.set_tile(0, 1, Tile::NS);
        board.set_tile(2, 2, Tile::NW);

        let expected: Mainboard = SAMPLE2.parse().unwrap();
        assert_eq!(board.data, expected.data);
    }

    #[test]
    fn test_mainboard_set_tile_overwrites_existing_tile() {
        let mut board: Mainboard = SAMPLE1.parse().unwrap();

        board.set_tile(4, 2, Tile::NW);

        assert_eq!(board.get_tile(4, 2), Some(Tile::NW));
        assert_eq!(board.get_tile(2, 4), Some(Tile::Damaged));
    }

    #[rstest]
    #[case::past_right_edge(4, 1)]
    #[case::past_bottom_edge(3, 2)]
    #[should_panic]
    fn test_mainboard_set_tile_out_of_bounds(#[case] x: usize, #[case] y: usize) {
        let mut board: Mainboard = "F--7\nL--J".parse().unwrap();
        board.set_tile(x, y, Tile::EW);
    }

    #[rstest]
    #[case::sample1(290_521, SAMPLE1)]
    #[case::sample2(50_104, SAMPLE2)]
    #[case::sample3(1_853_455, SAMPLE3)]
    #[case::real_input(7_889_053_572, &read_file("day09-data.txt"))]
    fn test_part1(#[case] expected: usize, #[case] input: &str) {
        assert_eq!(expected, part1(input));
    }

    #[rstest]
    #[case::sample1(662_985, SAMPLE1)]
    #[case::already_complete(50_104, SAMPLE2)]
    #[case::sample3(2_663_193, SAMPLE3)]
    #[case::real_input(8_669_295_451, &read_file("day09-data.txt"))]
    fn test_part2(#[case] expected: usize, #[case] input: &str) {
        assert_eq!(expected, part2(input));
    }
}
