use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use anyhow::Result;
use itertools::Itertools;

use aoc::todays_input;

#[derive(Debug, Hash, PartialEq, Eq)]
struct Point3d {
    x: isize,
    y: isize,
    z: isize,
}

impl Point3d {
    fn distance(&self, other: &Self) -> f64 {
        ((self.x - other.x).pow(2) as f64
            + (self.y - other.y).pow(2) as f64
            + (self.z - other.z).pow(2) as f64)
            .sqrt()
    }
}

impl FromStr for Point3d {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split(',');
        let x = parts
            .next()
            .ok_or("missing x")?
            .parse()
            .map_err(|_| "bad x")?;
        let y = parts
            .next()
            .ok_or("missing y")?
            .parse()
            .map_err(|_| "bad y")?;
        let z = parts
            .next()
            .ok_or("missing z")?
            .parse()
            .map_err(|_| "bad z")?;

        if parts.next().is_some() {
            return Err("too many components".into());
        }

        Ok(Point3d { x, y, z })
    }
}

#[derive(Debug)]
struct Circuit {
    point_ids: HashSet<usize>,
}

impl Circuit {
    fn new() -> Self {
        Self {
            point_ids: HashSet::new(),
        }
    }

    fn contains(&self, other: usize) -> bool {
        self.point_ids.contains(&other)
    }

    fn add(&mut self, other: usize) {
        self.point_ids.insert(other);
    }

    fn join(&mut self, other: &Self) {
        for p in other.point_ids.iter() {
            self.add(*p);
        }
    }
}

fn part1(input: &str, connections: usize) -> usize {
    let points: Vec<Point3d> = input.lines().map(|line| line.parse().unwrap()).collect();
    let mut distances: HashMap<(&Point3d, &Point3d), f64> = HashMap::new();
    for (a, b) in points.iter().tuple_combinations() {
        distances.insert((a, b), a.distance(b));
    }

    let mut circuits: Vec<Circuit> = vec![];
    let mut circuit_id_by_point_id: Vec<usize> = vec![];
    let mut id_by_point: HashMap<&Point3d, usize> = HashMap::new();

    for (i, p) in points.iter().enumerate() {
        let mut c = Circuit::new();
        c.add(i);
        circuits.push(c);
        circuit_id_by_point_id.push(i);
        id_by_point.insert(p, i);
    }

    let mut items: Vec<_> = distances.iter().collect();
    items.sort_by(|a, b| a.1.partial_cmp(b.1).unwrap());

    let mut count = 0;
    for ((a, b), _d) in items.iter() {
        let a_id = *id_by_point.get(a).unwrap();
        let b_id = *id_by_point.get(b).unwrap();
        let b_circuit_id = circuit_id_by_point_id[b_id];
        let b_circuit = &circuits[b_circuit_id];
        let b_points = b_circuit.point_ids.clone();

        let a_circuit_id = circuit_id_by_point_id[a_id];
        let a_circuit = &circuits[a_circuit_id];

        count += 1;
        if count > connections {
            break;
        }

        if a_circuit.contains(a_id) && a_circuit.contains(b_id) {
            continue;
        }
        let a_circuit = &mut circuits[a_circuit_id];
        for &pid in b_points.iter() {
            a_circuit.add(pid);
            circuit_id_by_point_id[pid] = a_circuit_id;
        }

        let b_circuit = &mut circuits[b_circuit_id];
        b_circuit.point_ids.clear();
    }

    circuits.sort_by_key(|c| c.point_ids.len());
    circuits.reverse();
    circuits[..3]
        .iter()
        .map(|c| c.point_ids.len())
        .fold(1, |a, b| a * b)
}

fn part2(input: &str) -> usize {
    let points: Vec<Point3d> = input.lines().map(|line| line.parse().unwrap()).collect();
    let mut distances: HashMap<(&Point3d, &Point3d), f64> = HashMap::new();
    for (a, b) in points.iter().tuple_combinations() {
        distances.insert((a, b), a.distance(b));
    }

    let mut circuits: Vec<Circuit> = vec![];
    let mut circuit_id_by_point_id: Vec<usize> = vec![];
    let mut id_by_point: HashMap<&Point3d, usize> = HashMap::new();

    for (i, p) in points.iter().enumerate() {
        let mut c = Circuit::new();
        c.add(i);
        circuits.push(c);
        circuit_id_by_point_id.push(i);
        id_by_point.insert(p, i);
    }

    let mut items: Vec<_> = distances.iter().collect();
    items.sort_by(|a, b| a.1.partial_cmp(b.1).unwrap());

    for ((a, b), _d) in items.iter() {
        let a_id = *id_by_point.get(a).unwrap();
        let b_id = *id_by_point.get(b).unwrap();
        let b_circuit_id = circuit_id_by_point_id[b_id];
        let b_circuit = &circuits[b_circuit_id];
        let b_points = b_circuit.point_ids.clone();

        let a_circuit_id = circuit_id_by_point_id[a_id];
        let a_circuit = &circuits[a_circuit_id];

        if a_circuit.contains(a_id) && a_circuit.contains(b_id) {
            continue;
        }
        let a_circuit = &mut circuits[a_circuit_id];
        for &pid in b_points.iter() {
            a_circuit.add(pid);
            circuit_id_by_point_id[pid] = a_circuit_id;
        }

        let b_circuit = &mut circuits[b_circuit_id];
        b_circuit.point_ids.clear();

        if circuits.iter().filter(|c| c.point_ids.len() > 0).count() == 1 {
            return (a.x * b.x) as usize;
        }
    }
    todo!();
}

fn main() -> Result<()> {
    let input = todays_input!()?;
    dbg!(part1(&input, 1000));
    dbg!(part2(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_EXAMPLE: &str = r#"162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689"#;

    #[test]
    fn test_part1_example() {
        assert_eq!(40, part1(PART1_EXAMPLE, 10));
    }

    #[test]
    fn test_part1() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(181584, part1(&input, 1000));
        Ok(())
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(25272, part2(PART1_EXAMPLE));
    }

    #[test]
    fn test_part2() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(8465902405, part2(&input));
        Ok(())
    }
}
