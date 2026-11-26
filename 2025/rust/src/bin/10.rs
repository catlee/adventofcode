use itertools::Itertools;

use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::FromStr,
};

use anyhow::Result;
use aoc::todays_input;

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
    fn press(&self, button: &Button) -> Self {
        let mut new_lights = self.lights.clone();
        for &i in button.wiring.iter() {
            new_lights[i] = !new_lights[i];
        }
        Self { lights: new_lights }
    }

    fn find_fewest_presses(&self, buttons: &[Button]) -> i64 {
        let target = Lights {
            lights: vec![false; self.lights.len()],
        };

        let mut queue = VecDeque::new();

        queue.push_back((0, self.clone()));
        let mut seen: HashSet<Vec<bool>> = HashSet::new();

        while let Some((presses, cur)) = queue.pop_front() {
            if seen.get(&cur.lights).is_some() {
                continue;
            }
            seen.insert(cur.lights.clone());
            for b in buttons {
                let next = cur.press(b);
                if next == target {
                    return presses + 1;
                }
                queue.push_back((presses + 1, next));
            }
        }

        panic!("couldn't find a solution");
    }
}

impl FromStr for Lights {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        if chars.next() != Some('[') {
            return Err("invalid lights str".into());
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

impl<'a> Joltage {
    fn new(n: usize) -> Self {
        Self { levels: vec![0; n] }
    }
    fn press(&self, button: &Button) -> Self {
        let mut new_levels = self.levels.clone();
        for &i in button.wiring.iter() {
            new_levels[i] += 1;
        }
        Self { levels: new_levels }
    }

    fn press_all(&self, buttons: &[&Button]) -> Self {
        let mut r = self.clone();
        for b in buttons {
            r = r.press(b);
        }
        r
    }

    fn parity(&self) -> Vec<i64> {
        self.levels.iter().map(|l| l % 2).collect::<Vec<i64>>()
    }

    fn find_parity_presses(&self, parity: &[i64], buttons: &[Button]) -> Vec<Vec<Button>> {
        let mut results = vec![];
        for btns in buttons.into_iter().powerset() {
            let j = Self::new(self.levels.len()).press_all(&btns);
            if j.parity() == parity {
                results.push(btns.into_iter().cloned().collect());
            }
        }
        results
    }

    fn find_fewest_presses(
        &self,
        buttons: &[Button],
        cache: &mut HashMap<Vec<i64>, Option<usize>>,
    ) -> Option<usize> {
        if let Some(result) = cache.get(&self.levels) {
            return *result;
        }
        if self.levels.iter().all(|&l| l == 0) {
            cache.insert(self.levels.clone(), Some(0));
            return Some(0);
        }

        let parity = self.parity();
        // Find button presses that bring levels to our target parity
        let presses = self.find_parity_presses(&parity, buttons);

        if presses.len() == 0 {
            cache.insert(self.levels.clone(), None);
            return None;
        }

        let zero = Joltage::new(self.levels.len());

        let result = presses
            .iter()
            .filter_map(|btns| {
                let b = btns.iter().collect::<Vec<&Button>>();
                let mut next = zero.press_all(&b);
                for i in 0..next.levels.len() {
                    next.levels[i] = (self.levels[i] - next.levels[i]) / 2;
                }
                if next.levels.iter().any(|&l| l < 0) {
                    None
                } else {
                    if let Some(n) = next.find_fewest_presses(buttons, cache) {
                        Some(btns.len() + 2 * n)
                    } else {
                        None
                    }
                }
            })
            .min();
        cache.insert(self.levels.clone(), result);
        result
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

            let mut cache = HashMap::new();
            let r = joltages.find_fewest_presses(&buttons, &mut cache);
            dbg!(line, &r);
            r.unwrap()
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
        let input = aoc::todays_input!()?;
        assert_eq!(520, part1(&input));
        Ok(())
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(33, part2(PART1_EXAMPLE));
    }

    #[test]
    fn test_part2() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(20626, part2(&input));
        Ok(())
    }
}
