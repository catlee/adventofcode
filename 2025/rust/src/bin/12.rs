use std::collections::HashMap;
use std::fmt;
use std::{collections::HashSet, fmt::Debug, str::FromStr};

use anyhow::Result;
use aoc::todays_input;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Shape([[char; 3]; 3]);

impl Shape {
    fn flip_x(&self) -> Self {
        let mut data = self.0;
        for row in &mut data {
            row.reverse();
        }
        Self(data)
    }

    fn rotate(&self) -> Self {
        let mut out = [['.'; 3]; 3];
        for y in 0..3 {
            for x in 0..3 {
                out[x][2 - y] = self.0[y][x];
            }
        }
        Shape(out)
    }

    fn variations(&self) -> HashSet<Self> {
        let mut result = HashSet::new();

        let mut cur = self.clone();
        for _ in 0..4 {
            result.insert(cur.clone());
            result.insert(cur.flip_x());
            cur = cur.rotate();
        }
        result
    }

    fn num_cells(&self) -> u8 {
        self.0
            .iter()
            .map(|row| row.iter().filter(|&c| *c == '#').count() as u8)
            .sum()
    }

    fn cells(&self, ox: usize, oy: usize, r: &Region) -> [u16; 9] {
        let mut result = [0u16; 9];
        let mut i = 0;
        for y in 0..3 {
            for x in 0..3 {
                if self.0[y][x] == '#' {
                    let idx = ox + x + (oy + y) * r.width;
                    result[i] = idx as u16;
                    i += 1;
                }
            }
        }
        result
    }
}

impl Debug for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..3 {
            f.write_str(&self.0[y].iter().collect::<String>())?;
            f.write_str("\n")?;
        }
        Ok(())
    }
}

impl FromStr for Shape {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let mut data = [['.'; 3]; 3];
        for (y, line) in s.lines().enumerate() {
            let chars = line.chars().collect::<Vec<char>>();
            for x in 0..3 {
                data[y][x] = chars[x];
            }
        }
        Ok(Shape(data))
    }
}

macro_rules! shape {
    ($($row:expr),+ $(,)?) => {
    Shape::from_str(&[$($row),+].join("\n")).unwrap()
    };
}

#[derive(Debug, Eq, Hash, PartialEq, Clone)]
struct Placement {
    cells: [u16; 9], // indexes into region
    len: u8,
    shape_id: u8,
}

type PlacementMap = HashMap<usize, HashSet<Placement>>;

#[derive(Clone)]
struct Region {
    width: usize,
    height: usize,
    presents: Vec<usize>,
    occupied: Vec<u64>,
}

impl Region {
    fn new(width: usize, height: usize) -> Self {
        let occupied = vec![0; ((width * height) + 63) / 64];
        Region {
            width,
            height,
            occupied,
            presents: vec![],
        }
    }
    fn is_set(&self, idx: usize) -> bool {
        self.occupied[idx >> 6] >> (idx & 63) & 1 == 1
    }

    fn set(&mut self, idx: usize) {
        self.occupied[idx >> 6] |= 1 << (idx & 63);
    }

    fn clear(&mut self, idx: usize) {
        self.occupied[idx >> 6] &= !(1 << (idx & 63));
    }

    fn gen_placements(&self, shape_id: u8, shape: &Shape) -> Vec<Placement> {
        let mut result = vec![];

        for v in shape.variations() {
            for x in 0..self.width - 2 {
                for y in 0..self.height - 2 {
                    result.push(Placement {
                        shape_id,
                        cells: v.cells(x, y, self),
                        len: v.num_cells(),
                    })
                }
            }
        }
        result
    }

    fn gen_placement_map(&self, shapes: &[Shape]) -> PlacementMap {
        let mut result: PlacementMap = HashMap::new();

        for (shape_id, shape) in shapes.iter().enumerate() {
            for p in self.gen_placements(shape_id as u8, shape) {
                for &idx in p.cells[..p.len as usize].iter() {
                    result
                        .entry(idx as usize)
                        .or_insert_with(|| HashSet::new())
                        .insert(p.clone());
                }
            }
        }

        result
    }

    fn place(&self, placement: &Placement) -> Option<Self> {
        if self.presents[placement.shape_id as usize] == 0 {
            return None;
        }

        if placement.cells[..placement.len as usize]
            .iter()
            .any(|&p| self.is_set(p as usize))
        {
            return None;
        }

        let mut presents = self.presents.clone();
        presents[placement.shape_id as usize] -= 1;

        let mut retval = Self::new(self.width, self.height);
        retval.presents = presents;
        retval.occupied = self.occupied.clone();

        for &p in placement.cells[..placement.len as usize].iter() {
            retval.set(p as usize);
        }

        Some(retval)
    }

    fn can_fit(&self, shapes: &[Shape]) -> bool {
        let area = self.width * self.height;

        let min_space_needed: usize = self
            .presents
            .iter()
            .enumerate()
            .map(|(i, &p_count)| p_count * shapes[i].num_cells() as usize)
            .sum();

        if min_space_needed > area {
            return false;
        }

        let num_presents: usize = self.presents.iter().sum();
        if num_presents <= (self.width / 3) * (self.height / 3) {
            return true;
        }

        let mut cache = HashMap::new();
        let placement_map = self.gen_placement_map(&shapes);

        self.fits(&placement_map, &mut cache)
    }

    fn fits(
        &self,
        placements: &PlacementMap,
        cache: &mut HashMap<(Vec<u64>, Vec<usize>), bool>,
    ) -> bool {
        if self.presents.iter().sum::<usize>() == 0 {
            return true;
        }

        let cache_key = (self.occupied.clone(), self.presents.clone());
        if let Some(&v) = cache.get(&cache_key) {
            return v;
        }

        eprintln!("looking for placements for {:?}", self.presents);
        eprintln!("{:?}", self);

        // Start at at 0,0, iterate through half our x/y positions?
        //  Ideally look +3 positions away from nearest occupied cell
        // Find placements that overlap with this position
        //  Apply placement; decrement presents
        //  Find any empty positions for which no placement can be applied. Fill them in.
        //  Recurse
        //  We can cache by (Region.occupied, presents)
        //
        for x in 0..self.width {
            for y in 0..self.height {
                let idx = x + y * self.width;
                if let Some(ps) = placements.get(&idx) {
                    for p in ps {
                        if let Some(r1) = self.place(p) {
                            let r2 = r1.fill(placements);
                            // eprintln!("r1: {:?}", r1);
                            // eprintln!("r2: {:?}", r2);
                            if r2.fits(placements, cache) {
                                cache.insert(cache_key.clone(), true);
                                return true;
                            }
                        }
                    }
                }
            }
        }
        cache.insert(cache_key.clone(), false);
        false
    }

    fn fill(&self, placements: &PlacementMap) -> Region {
        let mut result = self.clone();
        for x in 0..self.width {
            for y in 0..self.height {
                let idx = x + y * self.width;
                if result.is_set(idx) {
                    continue;
                }
                // Set this position if there are no placements that can be put here
                if let Some(ps) = placements.get(&idx) {
                    if ps.iter().all(|p| result.place(p).is_none()) {
                        result.set(idx);
                    }
                } else {
                    result.set(idx);
                }
            }
        }
        result
    }
}

impl FromStr for Region {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let (dims, amounts) = s.split_once(':').unwrap();
        let (width, height) = dims.split_once('x').unwrap();

        let width = width.parse().unwrap();
        let height = height.parse().unwrap();

        let occupied = vec![0; ((width * height) + 63) / 64];

        Ok(Self {
            width,
            height,
            occupied,
            presents: amounts
                .split_whitespace()
                .map(|p| p.trim().parse().unwrap())
                .collect(),
        })
    }
}

impl fmt::Debug for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Region {}x{}", self.width, self.height)?;
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = y * self.width + x;
                let c = if self.is_set(idx) { '#' } else { '.' };
                write!(f, "{c}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn part1(input: &str) -> usize {
    let mut shapes: Vec<Shape> = vec![];
    let mut regions: Vec<Region> = vec![];

    let mut lines = input.trim().lines();

    while let Some(line) = lines.next() {
        if line.contains("x") {
            regions.push(line.parse().unwrap());
            continue;
        }
        if line.contains(":") {
            // The next three lines are our shape
            shapes.push(
                lines
                    .by_ref()
                    .take(3)
                    .collect::<Vec<&str>>()
                    .join("\n")
                    .parse()
                    .unwrap(),
            );
        }
    }

    regions.iter().filter(|r| r.can_fit(&shapes)).count()
}

fn main() -> Result<()> {
    let input = todays_input!()?;
    dbg!(part1(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_EXAMPLE: &str = r#"
0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2
    "#;

    #[test]
    fn test_shape_flip_x() {
        let s = shape!("###", "#..", "###");

        let s1 = s.flip_x();

        assert_eq!(s1, shape!("###", "..#", "###"));
    }

    #[test]
    fn test_shape_rotate() {
        let s = shape!("#..", "##.", ".##",);

        let rotated = s.rotate();

        assert_eq!(rotated, shape!(".##", "##.", "#..",));
    }

    #[test]
    fn test_shape_variations() {
        // Asymmetric: should have all 8 symmetries.
        let s = shape!("#..", "#..", "##.",);
        assert_eq!(s.variations().len(), 8);

        // Fully symmetric: should collapse to 1.
        let full = shape!("###", "#.#", "###",);
        assert_eq!(full.variations().len(), 1);
    }

    #[test]
    fn test_shape_placements() {
        let mut r = Region::new(4, 4);
        r.presents = vec![1];
        let s = shape!("###", "#.#", "###",);

        let placements = r.gen_placements(0, &s);

        assert_eq!(4, placements.len());
    }

    #[test]
    fn test_shape_placement_map() {
        let mut r = Region::new(4, 4);
        r.presents = vec![1];
        let s = shape!("###", "#.#", "###",);
        let shapes = vec![s];

        let placements = r.gen_placement_map(&shapes);

        assert_eq!(16, placements.len());
    }

    #[test]
    fn test_shape_placements2() {
        let mut r = Region::new(4, 4);
        r.presents = vec![1];
        let s = shape!("###", "#..", "###",);

        let placements = r.gen_placements(0, &s);

        assert_eq!(16, placements.len());
    }

    #[test]
    fn test_region_fits() {
        let mut r = Region::new(4, 4);
        r.presents = vec![1];
        let s = shape!("###", "#..", "###",);
        let shapes = vec![s];

        let mut cache = HashMap::new();

        let placements = r.gen_placement_map(&shapes);

        assert!(r.fits(&placements, &mut cache));
    }

    #[test]
    fn test_region_doesnt_fit() {
        let mut r = Region::new(4, 4);
        r.presents = vec![2];
        let s = shape!("###", "#.#", "###",);
        let shapes = vec![s];

        let mut cache = HashMap::new();

        let placements = r.gen_placement_map(&shapes);

        assert!(!r.fits(&placements, &mut cache));
    }

    #[test]
    fn test_region_can_fit() {
        let mut r = Region::new(4, 4);
        r.presents = vec![1];
        let s = shape!("###", "#..", "###",);
        let shapes = vec![s];

        assert!(r.can_fit(&shapes));
    }

    #[test]
    fn test_region_cant_fit() {
        let mut r = Region::new(4, 4);
        r.presents = vec![2];
        let s = shape!("###", "#.#", "###",);
        let shapes = vec![s];

        assert!(!r.can_fit(&shapes));
    }

    #[test]
    fn test_part1_example() {
        assert_eq!(2, part1(PART1_EXAMPLE));
    }

    #[test]
    fn test_part1() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(469, part1(&input));
        Ok(())
    }
}
