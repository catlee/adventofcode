use aoc2026::read_file;
use owo_colors::Style;

const COLOURS: &[u8; 6] = b"roygbv";
const N: usize = COLOURS.len();

const STYLES: [Style; 6] = [
    Style::new().red(),
    Style::new().truecolor(255, 165, 0),
    Style::new().yellow(),
    Style::new().green(),
    Style::new().blue(),
    Style::new().purple(),
];

fn travel(start: u8, end: u8) -> Vec<usize> {
    let mut result = vec![];

    let start_idx = COLOURS
        .iter()
        .position(|&c| c == start)
        .expect("valid char");
    let mut end_idx = COLOURS.iter().position(|&c| c == end).expect("valid char");

    if end_idx <= start_idx {
        end_idx += N;
    }

    for i in (start_idx + 1)..(end_idx + 1) {
        result.push(i % N);
    }
    result
}

fn part1(program: &str) -> usize {
    let mut distance = 0;
    let mut current = b'r';
    for next in program.bytes() {
        let moves = travel(current, next);
        distance += moves.len();
        current = next;
        for m in moves {
            let c = char::from(COLOURS[m]);
            print!("{}", STYLES[m].style(c));
        }
    }
    println!();
    distance
}

fn colour_index(colour: u8) -> usize {
    COLOURS
        .iter()
        .position(|&c| c == colour)
        .expect("valid colour")
}

fn part2(program: &str) -> usize {
    let mut counts = [0; N];

    for c in program.bytes() {
        let i = colour_index(c);
        counts[i] += 1;
    }

    let mut distance = 0;

    let mut last = 0;

    for step in 0..N {
        // Walk backwards, starting with red (index 0)
        let dest = (N - step) % N;

        if counts[dest] == 0 {
            continue;
        }

        // Distance from our last step
        let mut travel_distance = (N + dest - last) % N;
        if travel_distance == 0 {
            // We went back to the same colour
            travel_distance = N;
        }
        travel_distance += (counts[dest] - 1) * N;
        distance += travel_distance;

        last = dest;
    }
    distance
}

fn main() {
    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1(&read_file("day02-data.txt").trim()), 3415);

    assert_eq!(part2("rybryb"), 32);
    println!();
    assert_eq!(part2("vrvbvg"), 33);
    println!();
    assert_eq!(part2("groovyyoyo"), 55);
    println!();
    assert_eq!(part2(&read_file("day02-data.txt").trim()), 5467);

    println!("Ok!");
}
