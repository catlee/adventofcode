use std::collections::{HashMap, hash_map};
use std::fmt::Debug;
use std::fs::read_to_string;
use std::str::FromStr;

use itertools::Itertools;

fn parse_lines<'a, T: FromStr>(lines: impl Iterator<Item = &'a str>) -> impl Iterator<Item = T>
where
    <T as FromStr>::Err: Debug,
{
    lines
        .filter(|l| !l.is_empty())
        .map(|l| l.parse().expect("valid line"))
}

fn read_file(filename: &str) -> String {
    let path = format!("data/{}", filename);
    read_to_string(path).expect(&format!("file is readable: {}", filename))
}

fn day1<I>(filename: &str, select_fn: impl FnOnce(hash_map::IntoIter<i32, i32>) -> I) -> i32
where
    I: Iterator<Item = (i32, i32)>,
{
    let data = read_file(filename);
    let mut counts: HashMap<i32, i32> = HashMap::new();
    let lines = data.lines();
    for number in parse_lines::<i32>(lines) {
        *counts.entry(number).or_insert(0) += 1;
    }

    select_fn(counts.into_iter()).map(|x| x.0).product()
}

fn part1(filename: &str) -> i32 {
    day1(filename, |iter| iter.k_largest_by_key(3, |a| a.1))
}

fn part2(filename: &str) -> i32 {
    day1(filename, |iter| iter.k_smallest_by_key(3, |a| a.1))
}

fn main() {
    assert_eq!(part1("day01-sample.txt"), 186276);
    assert_eq!(part1("day01-data.txt"), 164978112);

    assert_eq!(part2("day01-sample.txt"), 193050);
    assert_eq!(part2("day01-data.txt"), 115458408);

    println!("Ok!");
}
