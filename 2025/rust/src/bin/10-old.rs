use std::fmt;
use std::ops::RangeInclusive;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    ops::Mul,
    str::FromStr,
};

use anyhow::Result;
use aoc::todays_input;

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
struct Lights {
    lights: Vec<bool>,
}

#[derive(Debug)]
struct Button {
    wiring: HashSet<usize>,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let nums = s[1..s.len() - 1]
            .split(',')
            .map(|n| n.parse::<usize>().unwrap());
        Ok(Self {
            wiring: nums.collect(),
        })
    }
}

impl Lights {
    fn press(&self, button: &Button) -> Self {
        let mut new_lights = self.lights.clone();
        for &i in button.wiring.iter() {
            new_lights[i] = !new_lights[i];
        }
        Self { lights: new_lights }
    }

    fn find_fewest_presses(&self, buttons: &[Button]) -> usize {
        let target = vec![false; self.lights.len()];

        panic!("couldn't find a solution");
    }
}

impl FromStr for Lights {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        if chars.next() != Some('[') {
            return Err("invalid lights str".into());
        }
        let mut lights = vec![];
        for c in chars {
            match c {
                '.' => lights.push(false),
                '#' => lights.push(true),
                ']' => break,
                _ => return Err("invalid lights str".into()),
            }
        }
        Ok(Self { lights })
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Matrix {
    rows: Vec<Vec<i64>>,
    m: usize, // rows
    n: usize, // columns
}

impl Matrix {
    fn from_rows(rows: Vec<Vec<i64>>) -> Self {
        let m = rows.len();
        let n = rows.first().map_or(0, |r| r.len());

        for (i, r) in rows.iter().enumerate() {
            assert_eq!(
                r.len(),
                n,
                "row {} has length {}, expected {}",
                i,
                r.len(),
                n
            );
        }

        Matrix { rows, m, n }
    }

    fn identity(n: usize) -> Self {
        let mut rows = vec![vec![0; n]; n];
        for i in 0..n {
            rows[i][i] = 1;
        }
        Self::from_rows(rows)
    }

    // Create an m x n matrix where m is the number of rows, n is the number of columns
    fn new(m: usize, n: usize) -> Self {
        Self::from_rows(vec![vec![0; n]; m])
    }

    fn mul(&self, other: &Self) -> Self {
        assert_eq!(self.n, other.m, "dimension mismatch");

        let mut rows = vec![vec![0; other.n]; self.m];
        for i in 0..self.m {
            for j in 0..other.n {
                let mut acc = 0;
                for k in 0..self.n {
                    acc += self.rows[i][k] * other.rows[k][j];
                }
                rows[i][j] = acc;
            }
        }
        Self::from_rows(rows)
    }

    fn swap_rows(&mut self, i: usize, j: usize) {
        self.rows.swap(i, j);
    }

    // h.rows[i] -= h.rows[rank] * n
    // h.sub_mul_row(i, rank, n);
    fn sub_mul_row(&mut self, dest: usize, source: usize, n: i64) {
        let row: Vec<i64> = self.rows[source].iter().map(|i| i * n).collect();
        for i in 0..self.n {
            self.rows[dest][i] -= row[i];
        }
    }

    fn row_echelon(&self, b: &Matrix) -> (Matrix, Matrix, Matrix) {
        assert_eq!(1, b.n);
        let mut u = Self::identity(self.m);
        let mut h = self.clone();
        let mut y = b.clone();

        let mut rank = 0;

        for col in 0..self.n {
            // find pivot row for this column - one which has a non-zero at column col
            let mut pivot_row = None;
            for i in rank..self.m {
                if h.rows[i][col] != 0 {
                    pivot_row = Some(i);
                    break;
                }
            }
            let Some(piv) = pivot_row else {
                continue;
            };

            // Swap rows into place
            if piv != rank {
                h.swap_rows(rank, piv);
                u.swap_rows(rank, piv);
                y.swap_rows(rank, piv);
            }

            // Ensure other columns are 0
            for i in 0..self.m {
                if i == rank {
                    continue;
                }
                let n = h.rows[i][col];
                if n != 0 {
                    // rows[i] -= rows[rank] * n
                    h.sub_mul_row(i, rank, n);
                    u.sub_mul_row(i, rank, n);
                    y.sub_mul_row(i, rank, n);
                }
            }

            rank += 1;
            if rank == self.m {
                break;
            }
        }

        (h, u, y)
    }

    fn column_vector(&self, col: usize) -> Vec<i64> {
        (0..self.m).map(|row| self.rows[row][col]).collect()
    }

    fn append_col(&mut self, col: Vec<i64>) {
        assert_eq!(self.m, col.len());

        for (i, row) in self.rows.iter_mut().enumerate() {
            row.push(col[i]);
        }

        self.n += 1;
    }

    fn split_free_vars(&self) -> (Matrix, Matrix) {
        let mut pivots = Matrix::new(self.m, 0);
        let mut free = Matrix::new(self.m, 0);

        let mut rank = 0;

        for col in 0..self.n {
            // col i is a pivot col if col[rank] == 1
            let col = self.column_vector(col);
            if rank < self.m && col[rank] == 1 {
                pivots.append_col(col);
                rank += 1;
            } else {
                free.append_col(col);
            }
        }

        (pivots, free)
    }

    fn bump(bounds: &Vec<RangeInclusive<i64>>, cur: &mut Vec<i64>) -> bool {
        for i in 0..bounds.len() {
            cur[i] += 1;
            if cur[i] <= *bounds[i].end() {
                return true;
            }
            cur[i] = *bounds[i].start()
        }
        false
    }

    fn backsub(
        &self,
        free: &Matrix,
        target: &Matrix,
        bounds: &Vec<RangeInclusive<i64>>,
    ) -> Vec<Matrix> {
        let mut results = vec![];

        let mut cur_free: Vec<i64> = bounds.iter().map(|b| *b.start()).collect();

        let mut m = self.clone();
        for i in 0..free.n {
            m.append_col(free.column_vector(i));
        }
        // dbg!(&m);

        loop {
            // Our current guess
            let mut cur = Matrix::new(m.n, 1);

            for i in 0..m.n {
                if i >= self.m {
                    // Grab from the current free guess
                    cur.rows[i][0] = cur_free[i - self.n];
                } else {
                    let x: i64 = free.rows[i]
                        .iter()
                        .enumerate()
                        .map(|(j, f)| cur_free[j] * f)
                        .sum();
                    cur.rows[i][0] = target.rows[i][0] - x;
                }
            }
            // dbg!(&cur, &cur_free);

            if &m * &cur == *target {
                if cur.rows.iter().all(|row| row[0] >= 0) {
                    results.push(cur);
                }
            }

            if !Matrix::bump(bounds, &mut cur_free) {
                break;
            }
        }

        results
    }
}

impl std::fmt::Debug for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Matrix [")?;

        for row in &self.rows {
            writeln!(f, "  {:?}", row)?;
        }

        write!(f, "]")
    }
}

impl Mul<&Matrix> for &Matrix {
    type Output = Matrix;

    fn mul(self, rhs: &Matrix) -> Matrix {
        self.mul(&rhs)
    }
}

macro_rules! matrix {
    ( $( [ $( $x:expr ),* $(,)? ] ),* $(,)? ) => {
        Matrix::from_rows(
            vec![
                $(
                    vec![ $( $x ),* ],
                )*
            ]
        )
    };
}

macro_rules! vector {
    ( $( $x:expr ),* $(,)? ) => {
        Matrix::from_rows(vec![
            $( vec![$x], )*
        ])
    };
}

#[derive(Clone, Eq, Hash, PartialEq)]
struct Joltage {
    levels: Vec<i64>,
}

impl Joltage {
    fn find_fewest_presses(&self, buttons: &[Button]) -> i64 {
        // Convert our buttons into a matrix
        dbg!(&buttons);
        dbg!(&self.levels);

        let mut a = Matrix::new(self.levels.len(), buttons.len());
        for (i, b) in buttons.iter().enumerate() {
            for w in b.wiring.iter() {
                a.rows[*w][i] = 1;
            }
        }
        let mut b = Matrix::new(self.levels.len(), 0);
        b.append_col(self.levels.clone());

        let (h, u, y) = a.row_echelon(&b);

        dbg!(&h, &u, &y);

        let (pivots, free) = h.split_free_vars();

        let most = self.levels.iter().max().unwrap();
        let bounds = (0..free.n)
            .map(|i| RangeInclusive::new(0, *most as i64))
            .collect();

        let mut results = pivots.backsub(&free, &y, &bounds);

        dbg!(&bounds);
        dbg!(&results);

        results.sort_by_key(|m| m.rows.iter().map(|row| row[0]).sum::<i64>());
        results[0].rows.iter().map(|row| row[0]).sum()
    }
}

impl FromStr for Joltage {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let levels = s[1..s.len() - 1]
            .split(',')
            .map(|n| n.parse::<i64>().unwrap())
            .collect();
        Ok(Self { levels })
    }
}

fn part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| {
            let i = line.find(']').unwrap();
            let lights = line[..i].parse::<Lights>().unwrap();

            let i = line.find('(').unwrap();
            let j = line.find('{').unwrap();
            let buttons: Vec<Button> = line[i..j - 1]
                .split_ascii_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();

            lights.find_fewest_presses(&buttons)
        })
        .sum()
}

fn part2(input: &str) -> i64 {
    input
        .trim()
        .lines()
        .map(|line| {
            let i = line.find('(').unwrap();
            let j = line.find('{').unwrap();

            let buttons: Vec<Button> = line[i..j - 1]
                .split_ascii_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();

            let joltages: Joltage = line[j..].parse().unwrap();

            joltages.find_fewest_presses(&buttons)
        })
        .sum()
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
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
    "#;

    #[test]
    #[ignore]
    fn test_parse_lights() {
        assert_eq!(
            [false, true, true, false],
            "[.##.]".parse::<Lights>().unwrap().lights.as_slice()
        );
    }

    #[test]
    #[ignore]
    fn test_part1_example() {
        assert_eq!(7, part1(PART1_EXAMPLE));
    }

    #[test]
    #[ignore]
    fn test_part1() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(520, part1(&input));
        Ok(())
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(33, part2(PART1_EXAMPLE));
    }

    #[test]
    #[ignore]
    fn test_part2() -> Result<()> {
        let input = aoc::todays_input!()?;
        assert_eq!(0, part2(&input));
        Ok(())
    }

    #[test]
    fn test_matrix_identity() {
        let m1 = Matrix::identity(3);
        let m2 = Matrix::identity(3);
        let m3 = &m1 * &m2;

        assert_eq!(3, m3.m);
        assert_eq!(3, m3.n);
        assert_eq!(m1, m3);
    }

    #[test]
    fn test_matrix_mul1() {
        let m1 = Matrix::identity(3);
        let mut m2 = Matrix::new(3, 1);
        m2.rows[0][0] = 5;
        m2.rows[1][0] = 2;
        m2.rows[2][0] = -2;

        let m3 = &m1 * &m2;

        assert_eq!(matrix![[5], [2], [-2]], m3);
        assert_eq!(vector![5, 2, -2], m3);
    }

    #[test]
    fn test_matrix_mul2() {
        let a = matrix![[1, 2, 3], [4, 5, 6], [7, 8, 9]];

        let b = matrix![[9, 8, 7], [6, 5, 4], [3, 2, 1]];

        let c = &a * &b;

        assert_eq!(c, matrix![[30, 24, 18], [84, 69, 54], [138, 114, 90],]);
    }

    #[test]
    fn test_matrix_row_echelon1() {
        let a = matrix![
            [0, 0, 0, 0, 1, 1],
            [0, 1, 0, 0, 0, 1],
            [0, 0, 1, 1, 1, 0],
            [1, 1, 0, 1, 0, 0],
        ];

        let b = vector![3, 5, 4, 7];

        let (h, u, y) = a.row_echelon(&b);
        assert_eq!(
            u,
            matrix![[0, -1, 0, 1], [0, 1, 0, 0], [-1, 0, 1, 0], [1, 0, 0, 0]]
        );

        assert_eq!(
            h,
            matrix![
                [1, 0, 0, 1, 0, -1],
                [0, 1, 0, 0, 0, 1],
                [0, 0, 1, 1, 0, -1],
                [0, 0, 0, 0, 1, 1],
            ]
        );

        let y1 = &u * &b;
        assert_eq!(y, vector![2, 5, 1, 3]);
        assert_eq!(y, y1);
    }

    #[test]
    fn test_matrix_row_echelon2() {
        let a = matrix![
            [1, 0, 1, 1, 0],
            [0, 0, 0, 1, 1],
            [1, 1, 0, 1, 1],
            [1, 1, 0, 0, 1],
            [1, 0, 1, 0, 1],
        ];

        let b = vector![7, 5, 12, 7, 2];

        let (h, _u, y) = a.row_echelon(&b);

        assert_eq!(
            h,
            matrix![
                [1, 0, 1, 0, 0],
                [0, 1, -1, 0, 0],
                [0, 0, 0, 1, 0],
                [0, 0, 0, 0, 1],
                [0, 0, 0, 0, 0],
            ]
        );
        assert_eq!(y, vector![2, 5, 5, 0, 0]);
    }

    #[test]
    fn test_matrix_extract_free_vars1() {
        let h = matrix![
            [1, 0, 0, 1, 0, -1],
            [0, 1, 0, 0, 0, 1],
            [0, 0, 1, 1, 0, -1],
            [0, 0, 0, 0, 1, 1],
        ];

        let (pivots, free) = h.split_free_vars();

        assert_eq!(
            matrix![[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]],
            pivots
        );

        assert_eq!(matrix![[1, -1], [0, 1], [1, -1], [0, 1]], free);
    }

    #[test]
    fn test_matrix_extract_free_vars2() {
        let h = matrix![
            [1, 0, 1, 0, 0],
            [0, 1, -1, 0, 0],
            [0, 0, 0, 1, 0],
            [0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0],
        ];

        let (pivots, free) = h.split_free_vars();

        assert_eq!(
            matrix![
                [1, 0, 0, 0],
                [0, 1, 0, 0],
                [0, 0, 1, 0],
                [0, 0, 0, 1],
                [0, 0, 0, 0],
            ],
            pivots
        );

        assert_eq!(vector![1, -1, 0, 0, 0], free);
    }

    #[test]
    fn test_matrix_backsub1() {
        let pivots = matrix![
            [1, 0, 0, 0],
            [0, 1, 0, 0],
            [0, 0, 1, 0],
            [0, 0, 0, 1],
            [0, 0, 0, 0],
        ];

        let free = vector![1, -1, 0, 0, 0];

        let targets = vector![2, 5, 5, 0, 0];

        let bounds = vec![(0..=12)];

        assert_eq!(
            vec![vector![2, 5, 5, 0, 0]],
            pivots.backsub(&free, &targets, &bounds)
        );
    }

    #[test]
    fn test_matrix_backsub2() {
        let pivots = matrix![[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]];

        let free = matrix![[1, -1], [0, 1], [1, -1], [0, 1]];

        let targets = vector![2, 5, 1, 3];

        let bounds = vec![(0..=7), (0..=7)];

        let mut results = pivots.backsub(&free, &targets, &bounds);
        results.sort_by_key(|m| m.rows.iter().map(|row| row[0]).sum::<i64>());

        let x = vector![1, 3, 0, 1, 3, 2];

        assert!(
            results.contains(&x),
            "expected {:?} to contain {:?}",
            results,
            x
        );
    }
}
