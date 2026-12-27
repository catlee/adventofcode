use aoc2026::read_file;
use itertools::Itertools;

fn part1(input: &str) -> String {
    let (seed, pwoffset, pwlen) = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect_tuple()
        .unwrap();

    let pwoffset = pwoffset.parse::<usize>().unwrap();
    let pwlen = pwlen.parse::<usize>().unwrap();

    (pwoffset..(pwoffset + pwlen))
        .map(|i| char_at(seed, i))
        .collect()
}

fn length_of(seed_len: usize, step: usize) -> usize {
    seed_len + (step * (step + 1)) / 2
}

fn step_for(seed_len: usize, pos: usize) -> usize {
    let mut i = ((1 + 8 * (pos - seed_len)).isqrt() - 1) / 2;
    if length_of(seed_len, i) < pos {
        i += 1;
    }
    i
}

fn char_at(seed: &str, p: usize) -> char {
    let mut p0 = p;
    while p0 > seed.len() {
        let n = step_for(seed.len(), p0);
        let ln = length_of(seed.len(), n);
        p0 = n + ln - p0;
    }
    seed.chars().nth(p0 - 1).unwrap()
}

fn part2(input: &str) -> String {
    let (seed, pwoffset, pwlen) = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect_tuple()
        .unwrap();

    let pwoffset = pwoffset.parse::<usize>().unwrap();
    let pwlen = pwlen.parse::<usize>().unwrap();

    (pwoffset..(pwoffset + pwlen))
        .map(|i| char_at(seed, 100_000_000_000_000 + i))
        .collect()
}

fn main() {
    let input = read_file("day08-data.txt");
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
    use aoc2026::read_file;
    use rstest::rstest;

    use super::*;

    const SAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[rstest]
    #[case("dceacbed", SAMPLE)]
    #[case("pqrpnrkjpnhgkjpq", &read_file("day08-data.txt"))]
    fn test_part1(#[case] expected: String, #[case] input: &str) {
        assert_eq!(expected, part1(input));
    }

    #[rstest]
    #[case("edebcaac", SAMPLE)]
    #[case("rhgkkrnhgkjpqrhg", &read_file("day08-data.txt"))]
    fn test_part2(#[case] expected: String, #[case] input: &str) {
        assert_eq!(expected, part2(input));
    }
}
