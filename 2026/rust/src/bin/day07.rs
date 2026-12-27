use std::collections::{HashMap, HashSet};

use aoc2026::read_file;

fn parse_coords(s: &str) -> (isize, isize) {
    let (a, b) = s.split_once(',').unwrap();
    [a, b].map(|i| i.parse().unwrap()).into()
}

fn parse_line(line: &str) -> Equation<'_> {
    let (label, rest) = line.split_once(" is ").expect("valid line");

    if let Some(coords) = rest.strip_prefix("at ") {
        let (x, y) = parse_coords(coords);
        Equation {
            coefficients: HashMap::from([(label, Number::from(1))]),
            constant: (Number::from(x), Number::from(y)),
        }
    } else if let Some((coords, from)) = rest.split_once(" from ") {
        let (dx, dy) = parse_coords(coords);
        Equation {
            coefficients: HashMap::from([(label, Number::from(1)), (from, Number::from(-1))]),
            constant: (Number::from(dx), Number::from(dy)),
        }
    } else if let Some(endpoints) = rest.strip_prefix("between ") {
        let (a, b) = endpoints.split_once(" and ").unwrap();
        Equation {
            coefficients: HashMap::from([
                (label, Number::from(2)),
                (a, Number::from(-1)),
                (b, Number::from(-1)),
            ]),
            constant: (Number::from(0), Number::from(0)),
        }
    } else {
        panic!("couldn't parse the line: {}", line);
    }
}

fn part1(input: &str) -> String {
    solve(input, "SHOVEL")
}

type Label<'a> = &'a str;

type Number = num_rational::Ratio<isize>;

#[derive(Debug)]
struct Equation<'a> {
    coefficients: HashMap<Label<'a>, Number>,
    constant: (Number, Number),
}

impl Equation<'_> {
    fn coefficient(&self, l: Label) -> Number {
        self.coefficients.get(l).copied().unwrap_or_default()
    }

    fn scale(&mut self, factor: Number) {
        for c in self.coefficients.values_mut() {
            *c *= factor;
        }
        self.constant = (self.constant.0 * factor, self.constant.1 * factor);
    }

    fn add_scaled(&mut self, other: &Self, factor: Number) {
        for (&k, &v) in &other.coefficients {
            *self.coefficients.entry(k).or_default() += v * factor;
        }
        self.coefficients.retain(|_, &mut v| v != Number::from(0));
        self.constant.0 += other.constant.0 * factor;
        self.constant.1 += other.constant.1 * factor;
    }

    fn eliminate(&mut self, other: &Self, label: Label) {
        let Some(x) = self.coefficients.get(label) else {
            return;
        };
        let factor = -x / other.coefficient(label);
        self.add_scaled(other, factor);
    }
}

fn solve(input: &str, target: Label) -> String {
    let mut equations: Vec<Equation> = input.lines().map(parse_line).collect();
    let labels: HashSet<Label> = equations
        .iter()
        .flat_map(|e| e.coefficients.keys())
        .copied()
        .filter(|&l| l != target)
        .collect();
    for l in labels {
        let Some(pivot_index) = equations
            .iter()
            .position(|e| e.coefficients.contains_key(l))
        else {
            continue;
        };
        let pivot = equations.swap_remove(pivot_index);
        for e in equations.iter_mut() {
            e.eliminate(&pivot, l);
        }
    }

    let target_e = equations
        .iter_mut()
        .find(|e| e.coefficients.len() == 1 && e.coefficients.contains_key(target))
        .expect("a solution");

    let factor = target_e.coefficient(target);
    target_e.scale(factor.recip());

    format!("{},{}", target_e.constant.0, target_e.constant.1)
}

fn part2(input: &str) -> String {
    solve(input, "X")
}

fn main() {
    let input = read_file("day07-data.txt");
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

    const SAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[rstest]
    #[case::absolute("A is at 10606,13707", &[("A", 1)], (10606, 13707))]
    #[case::relative("B is +17,-161 from A", &[("B", 1), ("A", -1)], (17, -161))]
    #[case::negative_x("C is -91,+60 from D", &[("C", 1), ("D", -1)], (-91, 60))]
    #[case::signed_zero("G is +0,-0 from H", &[("G", 1), ("H", -1)], (0, 0))]
    #[case::long_labels("CAMP is -3,-42 from SHOVEL", &[("CAMP", 1), ("SHOVEL", -1)], (-3, -42))]
    #[case::midpoint("SHOVEL is between F and C", &[("SHOVEL", 2), ("F", -1), ("C", -1)], (0, 0))]
    fn test_parse_line(
        #[case] line: &str,
        #[case] terms: &[(&str, isize)],
        #[case] (x, y): (isize, isize),
    ) {
        let eq = parse_line(line);
        let expected: HashMap<_, _> = terms.iter().map(|&(l, n)| (l, Number::from(n))).collect();

        assert_eq!(eq.coefficients, expected);
        assert_eq!(eq.constant, (Number::from(x), Number::from(y)));
    }

    #[test]
    fn test_equation_coefficient() {
        let eq = parse_line("M is between A and B");

        assert_eq!(eq.coefficient("M"), Number::from(2));
        assert_eq!(eq.coefficient("A"), Number::from(-1));
        assert_eq!(eq.coefficient("X"), Number::from(0));
    }

    #[test]
    fn test_equation_scale_by_negative_fraction() {
        let mut eq = parse_line("A is +3,-5 from B");
        eq.scale(Number::new(-1, 2));

        assert_eq!(
            eq.coefficients,
            HashMap::from([("A", Number::new(-1, 2)), ("B", Number::new(1, 2))])
        );
        assert_eq!(eq.constant, (Number::new(-3, 2), Number::new(5, 2)));
    }

    #[test]
    fn test_equation_add_scaled_cancels_shared_term() {
        let mut eq = parse_line("M is between A and B");
        let other = parse_line("M is +3,-5 from C");
        eq.add_scaled(&other, Number::from(-2));

        assert_eq!(
            eq.coefficients,
            HashMap::from([
                ("A", Number::from(-1)),
                ("B", Number::from(-1)),
                ("C", Number::from(2)),
            ])
        );
        assert_eq!(eq.constant, (Number::from(-6), Number::from(10)));
    }

    #[test]
    fn test_equation_eliminate_non_unit_pivot() {
        let mut eq = parse_line("A is +3,-5 from B");
        let pivot = parse_line("B is between C and D");
        eq.eliminate(&pivot, "B");

        // Any nonzero multiple of 2A - C - D = (6, -10) is equivalent.
        let factor = eq.coefficient("A") / Number::from(2);
        assert_ne!(factor, Number::from(0));
        assert_eq!(
            eq.coefficients,
            HashMap::from([("A", factor * 2), ("C", -factor), ("D", -factor)])
        );
        assert_eq!(eq.constant, (factor * 6, factor * -10));
    }

    #[test]
    fn test_equation_eliminate_known_position() {
        let mut eq = parse_line("A is +3,-5 from B");
        let pivot = parse_line("B is at 10,20");
        eq.eliminate(&pivot, "B");

        let a = eq.coefficient("A");
        assert_ne!(a, Number::from(0));
        assert_eq!(eq.coefficients, HashMap::from([("A", a)]));
        assert_eq!(eq.constant, (a * 13, a * 15));
    }

    #[rstest]
    #[case("10185,13797", SAMPLE)]
    #[case("17179,18476", &read_file("day07-data.txt"))]
    fn test_part1(#[case] expected: String, #[case] input: &str) {
        assert_eq!(expected, part1(input));
    }

    const OFFSET_CHAIN: &str = "A is at 10,10
A is between B and C
B is +2,+3 from X
X is +4,+5 from C";

    #[rstest]
    #[case::offset_chain("11,11", OFFSET_CHAIN)]
    #[case("14955,13453", &read_file("day07-data.txt"))]
    fn test_part2(#[case] expected: String, #[case] input: &str) {
        assert_eq!(expected, part2(input));
    }
}
