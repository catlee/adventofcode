use std::collections::{HashMap, VecDeque};
use std::fmt::Debug;
use std::fs::read_to_string;
use std::hash::Hash;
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

// BFS over nodes
// Returns distance map from starting point
// Given an adjacency function which returns adjacent nodes along with their distances
pub fn bfs<N, S, I>(start: N, initial: S, mut next: impl FnMut(N, S) -> I) -> HashMap<N, S>
where
    N: Copy + Eq + Hash,
    S: Copy,
    I: IntoIterator<Item = (N, S)>,
{
    let mut result = HashMap::<N, S>::new();
    result.insert(start, initial);

    let mut queue = VecDeque::<(N, S)>::new();
    queue.push_back((start, initial));

    while let Some((node, state)) = queue.pop_front() {
        for (ni, si) in next(node, state) {
            if !result.contains_key(&ni) {
                result.insert(ni, si);
                queue.push_back((ni, si));
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfs_includes_isolated_start_with_initial_state() {
        let result = bfs("start", 7, |_, _| Vec::<(&str, i32)>::new());
        assert_eq!(result, HashMap::from([("start", 7)]));
    }

    #[test]
    fn bfs_finds_shortest_edge_distances_in_cyclic_graph() {
        let graph = HashMap::from([
            ('a', vec!['b', 'c']),
            ('b', vec!['a', 'd']),
            ('c', vec!['a', 'e']),
            ('d', vec!['b', 'e']),
            ('e', vec!['c', 'd']),
        ]);
        let result = bfs('a', 0, |node, distance| {
            graph[&node].iter().map(move |&n| (n, distance + 1))
        });
        assert_eq!(
            result,
            HashMap::from([('a', 0), ('b', 1), ('c', 1), ('d', 2), ('e', 2)])
        );
    }

    #[test]
    fn bfs_accumulates_offsets_along_edges() {
        let graph = HashMap::from([
            ("B", vec![("D", (2, 3))]),
            ("D", vec![("B", (-2, -3)), ("C", (4, 5))]),
            ("C", vec![("D", (-4, -5))]),
        ]);
        let result = bfs("B", (0, 0), |node, (x, y)| {
            graph[node]
                .iter()
                .map(move |&(n, (dx, dy))| (n, (x + dx, y + dy)))
        });
        assert_eq!(
            result,
            HashMap::from([("B", (0, 0)), ("D", (2, 3)), ("C", (6, 8))])
        );
    }
}
