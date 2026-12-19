use aoc2026::read_file;
use itertools::Itertools;

fn matches_len(input: &str, step: usize) -> bool {
    // All known colours at positions with the same modulo step must be the same
    (0..step).all(|j| {
        input
            .bytes()
            .skip(j)
            .step_by(step)
            .filter(|&b| b != b'?')
            .all_equal()
    })
}

fn find_min(input: &str) -> usize {
    (1..=input.len())
        .find(|&step| matches_len(input, step))
        .expect("a solution")
}

fn part1(input: &str) -> usize {
    input.lines().map(find_min).sum()
}

fn part2(input: &str) -> usize {
    find_min(&input.replace('\n', ""))
}

fn main() {
    let input = read_file("day04-data.txt");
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
    #[case(3, "rgbrgbrgbr")]
    #[case(2, "?rv")]
    #[case(5, "o??v???y")]
    #[case(4, "??bg?v??")]
    #[case(1, "??b?????")]
    #[case(1, "???")]
    #[case(3, "rgb")]
    fn test_find_min(#[case] l: usize, #[case] s: &str) {
        assert_eq!(l, find_min(s));
    }

    #[rstest]
    #[case(
        16,
        "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
    )]
    #[case(8139, &read_file("day04-data.txt"))]
    fn test_part1(#[case] n: usize, #[case] input: &str) {
        assert_eq!(part1(input), n);
    }

    #[rstest]
    #[case(
        16,
        "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
    )]
    #[case(3, "rg\nbrg\nb\n")]
    #[case(1, "??\nb\n??")]
    #[case(1687, &read_file("day04-data.txt"))]
    fn test_part2(#[case] n: usize, #[case] input: &str) {
        assert_eq!(part2(input), n);
    }
}
