use anyhow::Result;
use aoc::todays_input;

fn part1(input: &str) -> isize {
    let mut numbers: Vec<Vec<isize>> = vec![];
    let mut ops: Vec<char> = vec![];

    for line in input.lines().map(str::trim) {
        let parts: Vec<&str> = line.split_ascii_whitespace().collect();
        if parts[0] == "*" || parts[0] == "+" {
            ops = parts.iter().map(|p| p.chars().next().unwrap()).collect();
        } else {
            numbers.push(parts.iter().map(|p| p.parse::<isize>().unwrap()).collect());
        }
    }

    (0..ops.len())
        .map(|i| match ops[i] {
            '+' => numbers.iter().map(|row| row[i]).fold(0, |a, b| a + b),
            '*' => numbers.iter().map(|row| row[i]).fold(1, |a, b| a * b),
            _ => panic!("unexpected op"),
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let lines = input
        .lines()
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<char>>>();
    let mut ops = vec![];
    let mut offsets = vec![];
    for (i, c) in lines.last().unwrap().iter().enumerate() {
        match c {
            '+' => {
                ops.push(c);
                offsets.push(i);
            }
            '*' => {
                ops.push(c);
                offsets.push(i);
            }
            ' ' => {}
            _ => panic!("bad op"),
        }
    }
    offsets.push(lines.last().unwrap().len() + 1);

    let problems = (0..ops.len())
        .map(|i| {
            let offset_range = offsets[i]..(offsets[i + 1] - 1);
            let nums = offset_range
                .map(|o| {
                    let n = lines[..lines.len() - 1]
                        .iter()
                        .map(|line| line[o])
                        .filter(|c| *c != ' ')
                        .collect::<String>();
                    n.parse::<usize>().unwrap()
                })
                .collect::<Vec<usize>>();

            match ops[i] {
                '+' => nums.iter().fold(0, |a, b| a + b),
                '*' => nums.iter().fold(1, |a, b| a * b),
                _ => panic!("unexpected op"),
            }
        })
        .collect::<Vec<usize>>();
    problems.iter().sum()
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

    const PART1_EXAMPLE: &str = r#"123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  "#;

    #[test]
    fn test_part1_example() {
        assert_eq!(4277556, part1(PART1_EXAMPLE));
    }

    #[test]
    fn test_part1() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(3525371263915, part1(&input));
        Ok(())
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(3263827, part2(PART1_EXAMPLE));
    }

    #[test]
    fn test_part2() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(6846480843636, part2(&input));
        Ok(())
    }
}
