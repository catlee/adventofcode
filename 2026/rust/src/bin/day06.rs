use aoc2026::read_file;

fn part1(input: &str) -> usize {
    todo!()
}

fn part2(input: &str) -> usize {
    todo!()
}

fn main() {
    let input = read_file("day06-data.txt");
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

    const SAMPLE: &str = "";

    #[rstest]
    #[case(0, SAMPLE)]
    // #[case(0, &read_file("day06-data.txt"))]
    fn test_part1(#[case] expected: usize, #[case] input: &str) {
        assert_eq!(expected, part1(input));
    }

    #[rstest]
    #[case(0, SAMPLE)]
    // #[case(0, &read_file("day06-data.txt"))]
    fn test_part2(#[case] expected: usize, #[case] input: &str) {
        assert_eq!(expected, part2(input));
    }
}
