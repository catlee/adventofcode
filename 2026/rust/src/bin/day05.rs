use std::{collections::HashSet, str::FromStr};

use aoc2026::read_file;

fn reachable(buttons: &[Button], max_presses: Option<usize>) -> usize {
    let mut press = 0;
    let mut seen = HashSet::<usize>::from([0]);
    let mut frontier = HashSet::<usize>::from([0]);

    loop {
        press += 1;
        if max_presses.is_some_and(|m| press > m) {
            break;
        }
        let mut next = HashSet::new();
        for b in buttons {
            for &v in &frontier {
                let v1 = b.press(v);
                if max_presses.is_none() && v1 >= 10000 {
                    continue;
                }
                next.insert(v1);
            }
        }
        frontier = &next - &seen;

        if frontier.is_empty() {
            break;
        }
        seen.extend(&frontier)
    }
    seen.iter().sum()
}

fn part1(input: &str) -> usize {
    let buttons = Button::parse_buttons(input).expect("valid input");

    reachable(&buttons, Some(3))
}

fn part2(input: &str) -> usize {
    let buttons = Button::parse_buttons(input).expect("valid input");

    reachable(&buttons, None)
}

fn main() {
    let input = read_file("day05-data.txt");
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

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Append { n: usize },
    Mult { n: usize },
    Div { n: usize },
    Replace { a: usize, b: usize },
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(rest) = s.strip_prefix('*') {
            let n = rest.parse::<usize>().map_err(|e| e.to_string())?;
            return Ok(Button::Mult { n });
        }
        if let Some(rest) = s.strip_prefix('/') {
            let n = rest.parse::<usize>().map_err(|e| e.to_string())?;
            return Ok(Button::Div { n });
        }
        if let Some((a, b)) = s.split_once("->") {
            let a = a.parse::<usize>().map_err(|e| e.to_string())?;
            let b = b.parse::<usize>().map_err(|e| e.to_string())?;
            return Ok(Button::Replace { a, b });
        }

        match s {
            "oct" => Ok(Button::Oct),
            "bksp" => Ok(Button::Bksp),
            _ => s
                .parse()
                .map(|n| Button::Append { n })
                .map_err(|e| e.to_string()),
        }
    }
}

impl Button {
    fn parse_buttons(input: &str) -> Result<Vec<Button>, String> {
        input
            .split(']')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(|t| t.trim_start_matches('[').parse())
            .collect()
    }

    fn press(&self, value: usize) -> usize {
        match self {
            Button::Append { n } => *n + (value * 10),
            Button::Mult { n } => *n * value,
            Button::Div { n } => value.div_euclid(*n),
            Button::Bksp => value / 10,
            Button::Oct => format!("{:o}", value).parse::<usize>().expect("valid int"),
            Button::Replace { a, b } => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("valid number"),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    fn press_buttons(input: &str) -> usize {
        let buttons = Button::parse_buttons(input).expect("valid input");

        buttons.iter().fold(0, |value, b| b.press(value))
    }

    #[rstest]
    #[case(4268, "[9] [*9] [/2] [1->9] [oct] [bksp]")]
    #[case(25282, &read_file("day05-data.txt"))]
    fn test_part1(#[case] n: usize, #[case] input: &str) {
        assert_eq!(n, part1(input));
    }

    #[rstest]
    #[case(1, "[9][oct][bksp]")]
    #[case(2, "[9][/2][/2]")]
    #[case(8, "[9][*9][bksp]")]
    #[case(89, "[9][*9][1->9]")]
    #[case(0, "")]
    #[case(123, "[1][2][3]")]
    #[case(42, "[7][*6]")]
    #[case(40, "[9] [*9] [/2]")]
    #[case(0, "[5][bksp]")]
    #[case(0, "[bksp]")]
    #[case(100, "[8][*8][oct]")]
    #[case(3232, "[1][2][1][2][1->3]")]
    #[case(22, "[1][1][1->2]")]
    #[case(99, "[1][1][*9][1->2]")]
    #[case(4, "[2][4][2->0]")]
    #[case(16, "[1][1][8][/7]")]
    #[case(2, "[1][1][8][/7][/7]")]
    #[case(808, "[1][0][1][1->8]")]
    #[case(8, "[0->8]")]
    #[case(173, "[1][2][3][oct]")]
    #[case(255, "[1][2][3][oct][oct]")]
    #[case(2, "[2][6][bksp]")]
    #[case(0, "[2][6][bksp][bksp][bksp]")]
    #[case(33, "[3][3]")]
    #[case(3, "[0][3]")]
    fn test_press_buttons(#[case] n: usize, #[case] input: &str) {
        assert_eq!(n, press_buttons(input));
    }

    #[rstest]
    #[case("9", Button::Append { n: 9 })]
    #[case("*3", Button::Mult { n: 3 })]
    #[case("/2", Button::Div { n: 2 })]
    #[case("1->9", Button::Replace { a: 1, b: 9 })]
    #[case("oct", Button::Oct)]
    #[case("bksp", Button::Bksp)]
    fn test_parse_button(#[case] input: &str, #[case] expected: Button) {
        assert_eq!(Ok(expected), input.parse::<Button>());
    }

    #[test]
    fn test_parse_buttons_unspaced_and_spaced_match() {
        assert_eq!(
            Button::parse_buttons("[9][*9][/2]"),
            Button::parse_buttons("[9] [*9] [/2]")
        );
    }

    #[test]
    fn test_parse_buttons_puzzle_example() {
        assert_eq!(
            Ok(vec![
                Button::Append { n: 9 },
                Button::Mult { n: 9 },
                Button::Div { n: 2 },
                Button::Replace { a: 1, b: 9 },
                Button::Oct,
                Button::Bksp,
            ]),
            Button::parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]")
        );
    }

    #[test]
    fn test_parse_buttons_unspaced() {
        assert_eq!(
            Ok(vec![Button::Append { n: 9 }, Button::Oct, Button::Bksp]),
            Button::parse_buttons("[9][oct][bksp]")
        );
    }

    #[test]
    fn test_parse_buttons_keeps_order_and_duplicates() {
        assert_eq!(
            Ok(vec![
                Button::Div { n: 2 },
                Button::Div { n: 2 },
                Button::Append { n: 9 },
            ]),
            Button::parse_buttons("[/2][/2][9]")
        );
    }

    #[test]
    fn test_parse_buttons_empty() {
        assert_eq!(Ok(vec![]), Button::parse_buttons(""));
    }

    #[test]
    fn test_parse_buttons_unknown_token_is_err() {
        assert!(Button::parse_buttons("[9] [nope]").is_err());
    }

    #[rstest]
    #[case("[]")]
    #[case("[*]")]
    #[case("[/]")]
    #[case("[->]")]
    #[case("[1->]")]
    #[case("[->9]")]
    fn test_parse_buttons_malformed_is_err_not_panic(#[case] input: &str) {
        assert!(Button::parse_buttons(input).is_err());
    }

    #[rstest]
    #[case(35332647, "[9] [*9] [/2] [1->9] [oct] [bksp]")]
    #[case(43083850, &read_file("day05-data.txt"))]
    fn test_part2(#[case] n: usize, #[case] input: &str) {
        assert_eq!(n, part2(input));
    }
}
