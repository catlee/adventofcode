use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

use aoc2026::read_file;

type Pos = (isize, isize);
type Light = usize;
type Neighbours = HashMap<Light, HashSet<Light>>;
type Anchor = (Light, Pos);
type Orientation = [[isize; 2]; 2];

fn parse_line(line: &str) -> (Light, Vec<Light>) {
    let (start, dests) = line.split_once("-").expect("valid line");
    let start = start.parse().expect("valid number");
    let dests = dests
        .split(",")
        .map(|d| d.parse().expect("valid number"))
        .collect();
    (start, dests)
}

fn parse_lines(input: &str) -> Neighbours {
    let mut neighbours = Neighbours::new();

    for line in input.lines() {
        let (start, dests) = parse_line(line);
        for d in dests {
            neighbours.entry(start).or_default().insert(d);
            neighbours.entry(d).or_default().insert(start);
        }
    }

    neighbours
}

fn distance_map(neighbours: &Neighbours, start: Light) -> HashMap<Light, usize> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut map = HashMap::from([(start, 0)]);

    while let Some((light, d)) = queue.pop_front() {
        for &n in &neighbours[&light] {
            if let Entry::Vacant(e) = map.entry(n) {
                e.insert(d + 1);
                queue.push_back((n, d + 1));
            }
        }
    }
    map
}

fn find_corners(neighbours: &Neighbours) -> Vec<Light> {
    // Find how many nodes there are
    let count = neighbours.keys().count();
    // Each side is
    let n = count.isqrt();

    debug_assert_eq!(count, n * n, "not a square");

    let corners: Vec<Light> = neighbours
        .iter()
        .filter_map(|(c, dests)| (dests.len() == 2).then_some(*c))
        .collect();

    debug_assert_eq!(4, corners.len(), "not enough corners");
    corners
}

fn part1(input: &str) -> usize {
    let neighbours = parse_lines(input);
    let arranged = arrange(&neighbours);

    // Each side of the square is this long
    let n = neighbours.len().isqrt() as isize;
    let target = (n / 2, n / 2);
    arranged
        .iter()
        .find_map(|(&l, &pos)| (pos == target).then_some(l))
        .expect("a light at the center")
}

fn arrange(neighbours: &Neighbours) -> HashMap<Light, Pos> {
    let corners = find_corners(neighbours);
    let n = neighbours.keys().count().isqrt();

    let c1 = corners[0];
    let m1 = distance_map(neighbours, c1);

    // Find the second corner. It's at d = (n-1) from c1
    let c2 = *corners
        .iter()
        .find(|c| m1[c] == n - 1)
        .expect("another corner");

    let m2 = distance_map(neighbours, c2);

    // Assign positions of all lights starting at c1
    // Assume c1 is top-left (0,0), and c2 is top-right (n-1, 0)
    //
    // For l at (r,c), it will have
    // d1 = (r + c) (distance from c1)
    // d2 = (r + (n - 1) - c) (distance from c2)
    // Solve for r & c
    // r = d1 - c
    // r = d2 + c - n + 1
    // d1 - c = d2 + c - n + 1
    // d1 - d2 + n - 1 = 2c
    // c = 0.5(d1 - d2 + n - 1)
    // r = d1 - c
    let mut coords = HashMap::<Light, Pos>::new();
    for l in neighbours.keys() {
        let d1 = m1[l] as isize;
        let d2 = m2[l] as isize;
        let col2: isize = d1 - d2 + n as isize - 1;
        debug_assert_eq!(col2 % 2, 0);
        let col = col2 / 2;
        let row = d1 - col;
        coords.insert(*l, (row, col));
    }

    coords
}

const ORIENTATIONS: [Orientation; 8] = [
    [[1, 0], [0, 1]],
    [[1, 0], [0, -1]],
    [[-1, 0], [0, 1]],
    [[-1, 0], [0, -1]],
    [[0, 1], [1, 0]],
    [[0, 1], [-1, 0]],
    [[0, -1], [1, 0]],
    [[0, -1], [-1, 0]],
];

fn orient((x, y): Pos, orient: &Orientation) -> Pos {
    (
        x * orient[0][0] + y * orient[0][1],
        x * orient[1][0] + y * orient[1][1],
    )
}

// Give the row,column of target within the neighbours map given anchors at the given positions
fn locate(neighbours: &Neighbours, anchors: &[Anchor], target: Light) -> Pos {
    let arranged = arrange(neighbours);
    let ((l0, pos0), rest) = anchors.split_first().expect("at least one anchor");

    ORIENTATIONS
        .iter()
        .find_map(|o| {
            let o0 = orient(arranged[l0], o);
            let offset = (pos0.0 - o0.0, pos0.1 - o0.1);

            let apply = |light: Light| {
                let (x, y) = orient(arranged[&light], o);
                (x + offset.0, y + offset.1)
            };

            rest.iter()
                .all(|&(li, posi)| apply(li) == posi)
                .then(|| apply(target))
        })
        .expect("a solution")
}

fn part2(input: &str, anchors: &[Anchor], target: Light) -> String {
    let neighbours = parse_lines(input);

    let pos = locate(&neighbours, anchors, target);
    format!("{},{}", pos.0, pos.1)
}

const REAL_ANCHORS: [(Light, Pos); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const REAL_TARGET: Light = 2026;

fn main() {
    let input = read_file("day06-data.txt");
    let input = input.trim();

    let part = std::env::args().nth(1);
    let part = part.as_deref();

    if part.is_none() || part == Some("1") {
        println!("{}", part1(input));
    }
    if part.is_none() || part == Some("2") {
        println!("{}", part2(input, &REAL_ANCHORS, REAL_TARGET));
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    const SAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[rstest]
    #[case::corner(4, [[0, 1, 2], [1, 2, 3], [2, 3, 4]])]
    #[case::edge(9, [[1, 0, 1], [2, 1, 2], [3, 2, 3]])]
    #[case::center(6, [[2, 1, 2], [1, 0, 1], [2, 1, 2]])]
    fn test_distance_map(#[case] start: Light, #[case] distances: [[usize; 3]; 3]) {
        let (input, grid) = sample_grid();
        let expected: HashMap<_, _> = grid
            .into_iter()
            .flatten()
            .zip(distances.into_iter().flatten())
            .collect();

        assert_eq!(expected, distance_map(&parse_lines(&input), start));
    }

    #[rstest]
    #[case(6, SAMPLE)]
    #[case(1533, &read_file("day06-data.txt"))]
    fn test_part1(#[case] expected: usize, #[case] input: &str) {
        assert_eq!(expected, part1(input));
    }

    /// Builds an n x n grid with scrambled IDs 1..=n*n, returning the manual text
    /// and the grid itself. Each line lists only the right and down neighbours, so
    /// some lights appear only on the right-hand side of a dash.
    fn generated_grid(n: usize) -> (String, Vec<Vec<Light>>) {
        // 7 is coprime with n*n for the sizes used below, so this is a permutation
        let grid: Vec<Vec<Light>> = (0..n)
            .map(|r| (0..n).map(|c| (r * n + c) * 7 % (n * n) + 1).collect())
            .collect();

        let mut lines = Vec::new();
        for r in 0..n {
            for c in 0..n {
                let mut dests = Vec::new();
                if c + 1 < n {
                    dests.push(grid[r][c + 1].to_string());
                }
                if r + 1 < n {
                    dests.push(grid[r + 1][c].to_string());
                }
                if !dests.is_empty() {
                    lines.push(format!("{}-{}", grid[r][c], dests.join(",")));
                }
            }
        }
        (lines.join("\n"), grid)
    }

    fn sample_grid() -> (String, Vec<Vec<Light>>) {
        (
            SAMPLE.to_string(),
            vec![vec![4, 9, 2], vec![1, 6, 5], vec![3, 8, 7]],
        )
    }

    /// All 8 rotations/flips of (r, c) within an n x n grid.
    fn symmetries(n: isize, (r, c): Pos) -> [Pos; 8] {
        let m = n - 1;
        [
            (r, c),
            (c, r),
            (m - r, c),
            (r, m - c),
            (m - r, m - c),
            (m - c, r),
            (c, m - r),
            (m - c, m - r),
        ]
    }

    #[rstest]
    #[case::sample(sample_grid())]
    #[case::grid_5x5(generated_grid(5))]
    #[case::grid_6x6(generated_grid(6))]
    fn test_arrange_places_every_light_once(#[case] (input, grid): (String, Vec<Vec<Light>>)) {
        let neighbours = parse_lines(&input);
        let layout = arrange(&neighbours);
        let n = grid.len() as isize;

        let expected_lights: HashSet<Light> = grid.iter().flatten().copied().collect();
        let placed: HashSet<Light> = layout.keys().copied().collect();
        assert_eq!(expected_lights, placed);

        let positions: HashSet<Pos> = layout.values().copied().collect();
        assert_eq!(layout.len(), positions.len(), "two lights share a position");

        for (&light, &(r, c)) in &layout {
            assert!(
                (0..n).contains(&r) && (0..n).contains(&c),
                "light {light} at ({r}, {c}) is outside the {n}x{n} grid"
            );
        }
    }

    #[rstest]
    #[case::sample(sample_grid())]
    #[case::grid_5x5(generated_grid(5))]
    #[case::grid_6x6(generated_grid(6))]
    fn test_arrange_wires_are_unit_length(#[case] (input, _grid): (String, Vec<Vec<Light>>)) {
        let neighbours = parse_lines(&input);
        let layout = arrange(&neighbours);

        for (&a, &(ar, ac)) in &layout {
            for (&b, &(br, bc)) in &layout {
                let adjacent = (ar - br).abs() + (ac - bc).abs() == 1;
                let wired = neighbours.get(&a).is_some_and(|s| s.contains(&b));
                assert_eq!(
                    wired, adjacent,
                    "lights {a} and {b}: wired = {wired}, adjacent in layout = {adjacent}"
                );
            }
        }
    }

    #[rstest]
    #[case::sample(sample_grid())]
    #[case::grid_5x5(generated_grid(5))]
    #[case::grid_6x6(generated_grid(6))]
    fn test_arrange_matches_grid_up_to_orientation(
        #[case] (input, grid): (String, Vec<Vec<Light>>),
    ) {
        let neighbours = parse_lines(&input);
        let layout = arrange(&neighbours);
        let n = grid.len() as isize;

        let matches = (0..8).any(|k| {
            grid.iter().enumerate().all(|(r, row)| {
                row.iter().enumerate().all(|(c, light)| {
                    layout.get(light) == Some(&symmetries(n, (r as isize, c as isize))[k])
                })
            })
        });
        assert!(
            matches,
            "layout is not a rotation/flip of the grid: {layout:?}"
        );
    }

    #[rstest]
    #[case::clockwise([[0, 1], [-1, 0]], (-3, -2))]
    #[case::counterclockwise([[0, -1], [1, 0]], (3, 2))]
    #[case::main_diagonal([[0, 1], [1, 0]], (-3, 2))]
    #[case::flip_columns([[1, 0], [0, -1]], (2, 3))]
    fn test_orient_signed_position(#[case] matrix: [[isize; 2]; 2], #[case] expected: Pos) {
        assert_eq!(expected, orient((2, -3), &matrix));
    }

    #[test]
    fn test_orient_covers_all_eight_symmetries() {
        let positions = ORIENTATIONS.map(|matrix| orient((2, 3), &matrix));
        let expected = [
            (2, 3),
            (2, -3),
            (-2, 3),
            (-2, -3),
            (3, 2),
            (3, -2),
            (-3, 2),
            (-3, -2),
        ];
        assert_eq!(HashSet::from(expected), HashSet::from(positions));
    }

    #[test]
    fn test_orient_keeps_the_origin_fixed() {
        for matrix in &ORIENTATIONS {
            assert_eq!((0, 0), orient((0, 0), matrix), "{matrix:?}");
        }
    }

    // Sample grid as (row, col):
    //   4 9 2
    //   1 6 5
    //   3 8 7
    const EXAMPLE_ANCHORS: [(Light, (isize, isize)); 3] =
        [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
    // Transposed (flipped across the main diagonal): x = 10 + col, y = 20 + row
    const FLIPPED_ANCHORS: [(Light, (isize, isize)); 3] =
        [(1, (10, 21)), (2, (12, 20)), (3, (10, 22))];
    // Rotated 90 degrees: x = 5 - col, y = row
    const ROTATED_ANCHORS: [(Light, (isize, isize)); 3] = [(1, (5, 1)), (2, (3, 0)), (3, (5, 2))];

    #[rstest]
    // the example from the puzzle text
    #[case(&EXAMPLE_ANCHORS, 7, (12, 22))]
    // the anchors themselves land where they were put
    #[case(&EXAMPLE_ANCHORS, 1, (11, 20))]
    #[case(&EXAMPLE_ANCHORS, 2, (10, 22))]
    #[case(&EXAMPLE_ANCHORS, 3, (12, 20))]
    // the rest of the grid
    #[case(&EXAMPLE_ANCHORS, 4, (10, 20))]
    #[case(&EXAMPLE_ANCHORS, 9, (10, 21))]
    #[case(&EXAMPLE_ANCHORS, 6, (11, 21))]
    #[case(&EXAMPLE_ANCHORS, 5, (11, 22))]
    #[case(&EXAMPLE_ANCHORS, 8, (12, 21))]
    // flipped orientation
    #[case(&FLIPPED_ANCHORS, 7, (12, 22))]
    #[case(&FLIPPED_ANCHORS, 5, (12, 21))]
    #[case(&FLIPPED_ANCHORS, 4, (10, 20))]
    // rotated orientation
    #[case(&ROTATED_ANCHORS, 7, (3, 2))]
    #[case(&ROTATED_ANCHORS, 4, (5, 0))]
    #[case(&ROTATED_ANCHORS, 6, (4, 1))]
    fn test_locate(
        #[case] anchors: &[(Light, (isize, isize))],
        #[case] target: Light,
        #[case] expected: (isize, isize),
    ) {
        let neighbours = parse_lines(SAMPLE);

        assert_eq!(expected, locate(&neighbours, anchors, target));
    }

    #[rstest]
    #[case("12,22", SAMPLE, &EXAMPLE_ANCHORS, 7)]
    #[case("44,37", &read_file("day06-data.txt"), &REAL_ANCHORS, REAL_TARGET)]
    fn test_part2(
        #[case] expected: &str,
        #[case] input: &str,
        #[case] anchors: &[(Light, (isize, isize))],
        #[case] target: Light,
    ) {
        assert_eq!(expected, part2(input, anchors, target));
    }
}
