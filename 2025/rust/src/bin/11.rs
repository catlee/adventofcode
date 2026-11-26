use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use anyhow::Result;
use aoc::todays_input;

#[derive(Debug)]
struct Graph {
    edges: HashMap<String, HashSet<String>>,
}

impl Graph {
    fn count_paths(&self, start: &str, end: &str) -> u32 {
        let mut cache = HashMap::new();

        self.count_paths_cached(start, end, &mut cache)
    }

    fn count_paths_cached<'a>(
        &'a self,
        start: &'a str,
        end: &'a str,
        cache: &mut HashMap<(&'a str, &'a str), u32>,
    ) -> u32 {
        if let Some(r) = cache.get(&(start, end)) {
            return *r;
        }

        let mut r = 0;
        for next in self.edges.get(start).unwrap().iter() {
            if next == end {
                r += 1
            } else {
                r += self.count_paths_cached(next, end, cache);
            }
        }
        cache.insert((start, end), r);
        r
    }

    fn count_paths_via(&self, start: &str, end: &str, via: Vec<&str>) -> u64 {
        let mut cache = HashMap::new();

        self.count_paths_via_cached(start, end, via, &mut cache)
    }

    fn count_paths_via_cached<'a>(
        &'a self,
        start: &'a str,
        end: &'a str,
        via: Vec<&'a str>,
        cache: &mut HashMap<(&'a str, &'a str, Vec<&'a str>), u64>,
    ) -> u64 {
        if let Some(r) = cache.get(&(start, end, via.clone())) {
            return *r;
        }

        let mut r = 0;
        for next in self.edges.get(start).unwrap().iter() {
            if next == end {
                if via.len() == 0 {
                    r += 1;
                }
            } else {
                let v = via.clone().into_iter().filter(|i| *i != next).collect();
                r += self.count_paths_via_cached(next, end, v, cache);
            }
        }
        cache.insert((start, end, via.clone()), r);
        r
    }
}

impl FromStr for Graph {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let mut edges = HashMap::new();
        for line in s.trim().lines() {
            let (from, tos) = line.split_once(':').unwrap();
            let tos = tos.trim().split(' ').collect::<Vec<&str>>();

            let from = from.to_string();

            let entry = edges.entry(from).or_insert(HashSet::new());
            for t in tos {
                entry.insert(t.into());
            }
        }

        Ok(Self { edges })
    }
}

fn part1(input: &str) -> u32 {
    let g: Graph = input.parse().unwrap();

    g.count_paths("you", "out")
}

fn part2(input: &str) -> u64 {
    let g: Graph = input.parse().unwrap();

    g.count_paths_via("svr", "out", vec!["dac", "fft"])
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
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out
    "#;

    #[test]
    fn test_part1_example() {
        assert_eq!(5, part1(PART1_EXAMPLE));
    }

    #[test]
    fn test_part1() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(500, part1(&input));
        Ok(())
    }

    const PART2_EXAMPLE: &str = r#"
svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out
"#;

    #[test]
    fn test_part2_example() {
        assert_eq!(2, part2(PART2_EXAMPLE));
    }

    #[test]
    fn test_part2() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(287039700129600, part2(&input));
        Ok(())
    }
}
