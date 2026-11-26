use std::{collections::HashSet, str::FromStr};

use anyhow::Result;
use aoc::todays_input;
use z3::{Config, Context, Optimize, SatResult, Solver, ast::Int};

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
struct Lights {
    lights: Vec<bool>,
}

#[derive(Debug, Clone)]
struct Button {
    wiring: HashSet<usize>,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let nums = s[1..s.len() - 1]
            .split(',')
            .map(|n| n.parse::<usize>().unwrap());
        Ok(Self {
            wiring: nums.collect(),
        })
    }
}

impl Lights {
    fn find_fewest_presses(&self, buttons: &[Button]) -> i64 {
        let n = buttons.len();
        let opt = Optimize::new();

        let xs: Vec<Int> = (0..n).map(|i| Int::new_const(format!("x{i}"))).collect();

        let zero = Int::from(0);
        for x in &xs {
            opt.assert(&x.ge(&zero));
        }

        let sum = xs.iter().fold(Int::from(0), |acc, x| acc + x);
        opt.minimize(&sum);

        match opt.check(&[]) {
            SatResult::Sat => {
                let m = opt.get_model().unwrap();
                let vals: Vec<i64> = xs
                    .iter()
                    .map(|x| m.eval(x, true).unwrap().as_i64().unwrap())
                    .collect();
                dbg!(&vals);
                return vals.iter().sum();
            }
            _ => {}
        };
        panic!("aah");
    }
}

impl FromStr for Lights {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        if chars.next() != Some('[') {
            return Err("".into());
        }
        let mut lights = vec![];
        for c in chars {
            match c {
                '.' => lights.push(false),
                '#' => lights.push(true),
                ']' => break,
                _ => return Err("invalid lights str".into()),
            }
        }
        Ok(Self { lights })
    }
}

fn part1(input: &str) -> i64 {
    input
        .trim()
        .lines()
        .map(|line| {
            let i = line.find(']').unwrap();
            let lights = line[..i].parse::<Lights>().unwrap();

            let i = line.find('(').unwrap();
            let j = line.find('{').unwrap();
            let buttons: Vec<Button> = line[i..j - 1]
                .split_ascii_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();

            lights.find_fewest_presses(&buttons)
        })
        .sum()
}

#[derive(Clone, Eq, Hash, PartialEq, PartialOrd, Ord, Debug)]
struct Joltage {
    levels: Vec<i64>,
}

impl Joltage {
    fn find_fewest_presses(&self, buttons: &[Button]) -> usize {
        todo!()
    }
}

impl FromStr for Joltage {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let levels = s[1..s.len() - 1]
            .split(',')
            .map(|n| n.parse::<i64>().unwrap())
            .collect();
        Ok(Self { levels })
    }
}

fn part2(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| {
            let i = line.find('(').unwrap();
            let j = line.find('{').unwrap();

            let buttons: Vec<Button> = line[i..j - 1]
                .split_ascii_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();

            let joltages: Joltage = line[j..].parse().unwrap();

            joltages.find_fewest_presses(&buttons)
        })
        .sum()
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
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
    "#;

    #[test]
    fn test_part1_example() {
        assert_eq!(7, part1(PART1_EXAMPLE));
    }

    #[test]
    fn test_part1() -> Result<()> {
        let input = aoc::fetch_input(2025, 10)?;
        assert_eq!(520, part1(&input));
        Ok(())
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(33, part2(PART1_EXAMPLE));
    }

    #[test]
    fn test_part2() -> Result<()> {
        let input = aoc::fetch_input(2025, 10)?;
        assert_eq!(20626, part2(&input));
        Ok(())
    }
}
