use std::collections::HashMap;

use clap::{Parser, ValueEnum};

#[derive(Parser)]
struct Args {
    #[arg(value_enum)]
    part: Part,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Part {
    P1,
    P2,
}

fn main() {
    let data = include_str!("../data/data");

    let args = Args::parse();
    let res = match args.part {
        Part::P1 => solve1(data),
        Part::P2 => solve2(data),
    };

    println!("ans: {}", res);
}

fn solve1(data: &str) -> usize {
    let mut path: Vec<_> = "roygbv".chars().collect();
    let mut counter = 0;
    for dir in data.trim().chars() {
        loop {
            path.rotate_left(1);
            counter += 1;
            if dir == path[0] {
                break;
            }
        }
    }
    counter
}

#[allow(unused_parens)]
fn solve2(data: &str) -> usize {
    let mut map: HashMap<char, usize> = HashMap::new();

    for c in data.chars() {
        map.entry(c).and_modify(|c| *c += 1).or_insert(1);
    }

    // This only works if all the keys are populated that is why we have an unwrap()
    let mut counter = 0;
    counter += (6 * (*map.get(&'r').unwrap()));
    counter += (6 * (*map.get(&'v').unwrap()));
    counter += (6 * (*map.get(&'b').unwrap()));
    counter += (6 * (*map.get(&'g').unwrap()));
    counter += (6 * (*map.get(&'y').unwrap()));
    counter += (6 * (*map.get(&'o').unwrap()));
    // This accounts for the change between each letter. For example; when
    // going from r->v the distance is 5, but every move after that is v->v
    // with a distance of 6.
    counter -= map.keys().len() - 1;
    counter

    // If you want to reuse the previous logic check out safe_solve2
}

#[allow(dead_code)]
fn safe_solve2(data: &str) -> usize {
    let mut map: HashMap<char, usize> = HashMap::new();

    for c in data.chars() {
        map.entry(c).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut new_input = String::new();
    new_input.push_str(&"r".repeat(*map.get(&'r').unwrap_or(&0)));
    new_input.push_str(&"v".repeat(*map.get(&'v').unwrap_or(&0)));
    new_input.push_str(&"b".repeat(*map.get(&'b').unwrap_or(&0)));
    new_input.push_str(&"g".repeat(*map.get(&'g').unwrap_or(&0)));
    new_input.push_str(&"y".repeat(*map.get(&'y').unwrap_or(&0)));
    new_input.push_str(&"o".repeat(*map.get(&'o').unwrap_or(&0)));
    solve1(&new_input)

}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA: &str = include_str!("../data/test");
    const TEST_RESULT: [usize; 4] = [16, 11, 30, 35];

    #[test]
    fn part1() {
        for (test, expected) in TEST_DATA.lines().zip(TEST_RESULT) {
            assert_eq!(solve1(test), expected);
        }
    }

    #[test]
    fn part2() {
        let data = ["roygbvroygbvroygbv"];
        let expected: [usize; 1] = [103];
        for (input, output) in data.iter().zip(expected) {
            assert_eq!(solve2(input), output);
        }
    }

    #[test]
    fn safe_solve2_check() {
        let data = ["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
        let expected: [usize; 4] = [32, 33, 55, 103];
        for (input, output) in data.iter().zip(expected) {
            assert_eq!(safe_solve2(input), output);
        }
    }
}
