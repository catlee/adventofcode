use std::collections::HashMap;

use aoc2026::read_file;

fn part1(input: &str) -> usize {
    let mut pending: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    let mut count = 0;

    for (y, line) in input.lines().enumerate() {
        let mut points = vec![];
        let bytes = line.as_bytes();
        for (x, &c) in bytes.iter().enumerate() {
            let candidates = pending.remove(&(x, y)).unwrap_or_default();
            if c != b'#' {
                continue;
            }
            for &x1 in &points {
                let size = x - x1;
                let pos = (x1, y + size);
                pending.entry(pos).or_default().push(x);
            }
            points.push(x);

            // Is this point the bottom left of a square?
            for x1 in candidates {
                if bytes[x1] == b'#' {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(input: &str) -> usize {
    let mut count = 0;
    let mut grid = Vec::<&[u8]>::new();
    let mut trees = Vec::<(usize, usize)>::new();

    for (y, line) in input.lines().enumerate() {
        let bytes = line.as_bytes();
        grid.push(bytes);
        for (x, &c) in bytes.iter().enumerate() {
            if c == b'#' {
                trees.push((x, y));
            }
        }
    }

    for (i, &(x1, y1)) in trees.iter().enumerate() {
        for &(x2, y2) in trees[i + 1..].iter() {
            if x2 <= x1 {
                continue;
            }
            let dx = x2 - x1;
            let dy = y2 - y1;

            if dy > x1 {
                break;
            }
            if y2 + dx >= grid.len() {
                continue;
            }

            let x3 = x2 - dy;
            let y3 = y2 + dx;

            let x4 = x1 - dy;
            let y4 = y1 + dx;

            if grid[y3][x3] == b'#' && grid[y4][x4] == b'#' {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let input = read_file("day03-data.txt");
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

    #[rstest]
    #[case(
        1,
        "#...#
.....
.....
.....
#...#"
    )]
    #[case(
        1,
        ".#..#
.....
.....
.#..#
....."
    )]
    #[case(
        1,
        ".....
.....
.##..
.##..
....."
    )]
    #[case(
        1,
        "#.###
.##.#
##.##
.#.#.
.##.#"
    )]
    #[case(
        2,
        "#..#
.##.
.##.
#..#"
    )]
    #[case(
        30,
        "#####
#####
#####
#####
#####"
    )]
    #[case(
        361,
        include_str!("../../data/day03-data.txt")
    )]
    fn test_part1(#[case] n: usize, #[case] map: &str) {
        assert_eq!(part1(map), n);
    }

    #[rstest]
    #[case::aligned(
        1,
        "#...#
.....
.....
.....
#...#"
    )]
    #[case::tilted(
        1,
        ".#...
....#
.....
#....
...#."
    )]
    #[case::diamond(
        1,
        "..#..
.....
#...#
.....
..#.."
    )]
    #[case::wide_tilt(
        1,
        "....#..
.......
#......
.......
......#
.......
..#...."
    )]
    #[case::aligned_lattice(
        6,
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
    )]
    #[case::rotated_lattice(
        6,
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
    )]
    #[case::irregular(
        5,
        "#.###
.##.#
##.##
.#.#.
.##.#"
    )]
    #[case::dense(
        196,
        "#######
#######
#######
#######
#######
#######
#######"
    )]
    #[case::part2(
        1880,
        include_str!("../../data/day03-data.txt")
    )]
    fn test_part2(#[case] n: usize, #[case] map: &str) {
        assert_eq!(part2(map), n);
    }
}
