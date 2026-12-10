use std::fmt::Debug;
use std::fs::read_to_string;
use std::str::FromStr;

pub fn parse_lines<'a, T: FromStr>(lines: impl Iterator<Item = &'a str>) -> impl Iterator<Item = T>
where
    <T as FromStr>::Err: Debug,
{
    lines
        .filter(|l| !l.is_empty())
        .map(|l| l.parse().expect("valid line"))
}

pub fn read_file(filename: &str) -> String {
    let path = format!("data/{}", filename);
    read_to_string(path).expect(&format!("file is readable: {}", filename))
}
