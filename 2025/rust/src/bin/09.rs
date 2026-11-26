use std::{ops::RangeInclusive, str::FromStr};

use anyhow::Result;
use aoc::todays_input;
use itertools::Itertools;

#[derive(Debug, Hash, PartialEq, Eq, Copy, Clone)]
struct Point2d {
    x: isize,
    y: isize,
}

impl FromStr for Point2d {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split(',');
        let x = parts
            .next()
            .ok_or("missing x")?
            .parse()
            .map_err(|_| "bad x")?;
        let y = parts
            .next()
            .ok_or("missing y")?
            .parse()
            .map_err(|_| "bad y")?;

        if parts.next().is_some() {
            return Err("too many components".into());
        }

        Ok(Point2d { x, y })
    }
}

struct Poly<'a> {
    points: &'a [Point2d],
}

impl<'a> Poly<'a> {
    fn contains_point(&self, p: &Point2d) -> bool {
        let mut inside = false;

        let n = self.points.len();

        for i in 0..n {
            let a = self.points[i];
            let b = self.points[(i + 1) % n];

            if a.x == p.x && a.y == p.y {
                return true;
            }
            if b.x == p.x && b.y == p.y {
                return true;
            }

            if (a.y > p.y) != (b.y > p.y) {
                let x = a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y);
                if x > p.x {
                    inside = !inside;
                }
            }
        }
        inside
    }

    fn intersects(&self, b1: &Point2d, b2: &Point2d) -> bool {
        let n = self.points.len();

        for i in 0..n {
            let a1 = self.points[i];
            let a2 = self.points[(i + 1) % n];

            let a_vert = a1.x == a2.x;
            let b_vert = b1.x == b2.x;

            match (a_vert, b_vert) {
                (true, false) => {
                    assert_eq!(b1.y, b2.y);
                    // a is vertical, b is horizontal
                    // a intersects b if a.x is in b1.x..=b2.x and
                    // b1.y is in a1.y..=a2.y
                    if a1.x > b1.x.min(b2.x)
                        && a1.x < b1.x.max(b2.x)
                        && b1.y > a1.y.min(a2.y)
                        && b1.y < a1.y.max(a2.y)
                    {
                        return true;
                    }
                }
                (false, true) => {
                    assert_eq!(a1.y, a2.y);
                    // b is vertical, a is horizontal
                    // b intersects a if b.x is in a1.x..=a2.x and
                    // a1.y is in b1.y..=cb.y
                    if b1.x > a1.x.min(a2.x)
                        && b1.x < a1.x.max(a2.x)
                        && a1.y > b1.y.min(b2.y)
                        && a1.y < b1.y.max(b2.y)
                    {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }
}

fn part1(input: &str) -> isize {
    let points = str::trim(input)
        .lines()
        .map(|line| line.parse().unwrap())
        .collect::<Vec<Point2d>>();

    let mut largest_area = 0;
    for (a, b) in points.iter().tuple_combinations() {
        let area = ((a.x - b.x).abs() + 1) * ((a.y - b.y).abs() + 1);
        largest_area = largest_area.max(area);
    }

    largest_area
}

fn part2(input: &str) -> isize {
    let points = str::trim(input)
        .lines()
        .map(|line| line.parse().unwrap())
        .collect::<Vec<Point2d>>();

    let mut largest_area = 0;

    let poly = Poly { points: &points };

    for (a, b) in points[..points.len() - 1].iter().tuple_combinations() {
        let corners = [
            *a,
            Point2d { x: b.x, y: a.y },
            *b,
            Point2d { x: a.x, y: b.y },
        ];

        // Check that all corners are inside
        if !corners.iter().all(|p| poly.contains_point(p)) {
            continue;
        }

        // Check that none of the edges intersect the polygon's edges
        let edges = [
            (corners[0], corners[1]),
            (corners[1], corners[2]),
            (corners[2], corners[3]),
            (corners[3], corners[0]),
        ];
        if edges.iter().any(|e| poly.intersects(&e.0, &e.1)) {
            continue;
        }

        let area = ((a.x - b.x).abs() + 1) * ((a.y - b.y).abs() + 1);
        largest_area = largest_area.max(area);
    }

    largest_area
}

fn main() -> Result<()> {
    let input = todays_input!()?;
    dbg!(part1(&input));
    dbg!(part2(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_EXAMPLE: &str = r#"
7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3
    "#;

    #[test]
    fn test_part1_example() {
        assert_eq!(50, part1(PART1_EXAMPLE));
    }

    #[test]
    fn test_part1() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(4748769124, part1(&input));
        Ok(())
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(24, part2(PART1_EXAMPLE));
    }

    #[test]
    fn test_part2() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(1525991432, part2(&input));
        Ok(())
    }
}
