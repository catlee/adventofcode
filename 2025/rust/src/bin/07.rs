use std::collections::HashSet;

use anyhow::Result;
use aoc::todays_input;

fn part1(input: &str) -> u32 {
    let mut sources: HashSet<usize> = HashSet::new();
    let mut barriers: HashSet<usize> = HashSet::new();
    let mut result = 0;

    for line in input.lines() {
        for (i, c) in line.chars().enumerate() {
            match c {
                'S' => {
                    sources.insert(i);
                }
                '^' => {
                    if sources.contains(&i) {
                        result += 1;
                    }
                    sources.remove(&i);
                    sources.insert(i - 1);
                    sources.insert(i + 1);
                    barriers.insert(i);
                }
                _ => {}
            }
        }
    }

    result
}

fn part2(input: &str) -> usize {
    let width = input.lines().next().unwrap().len();

    let mut timelines: Vec<usize> = vec![0; width];

    for line in input.lines() {
        let mut new_timelines: Vec<usize> = vec![0; width];
        for (i, c) in line.chars().enumerate() {
            match c {
                'S' => new_timelines[i] = 1,
                '.' => new_timelines[i] += timelines[i],
                '^' => {
                    new_timelines[i - 1] += timelines[i];
                    new_timelines[i + 1] += timelines[i];
                }
                _ => {}
            }
        }
        timelines = new_timelines;
    }

    timelines.iter().sum()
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

    const PART1_EXAMPLE: &str = r#".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
..............."#;

    #[test]
    fn test_part1_example() {
        assert_eq!(21, part1(PART1_EXAMPLE));
    }

    #[test]
    fn test_part1() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(1605, part1(&input));
        Ok(())
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(40, part2(PART1_EXAMPLE));
    }

    #[test]
    fn test_part2() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(29893386035180, part2(&input));
        Ok(())
    }
}
