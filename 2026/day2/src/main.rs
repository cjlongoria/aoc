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

fn solve2(data: &str) -> usize {
    let mut map: HashMap<char, usize> = HashMap::new();

    for c in data.chars() {
        map.entry(c).and_modify(|c| *c += 1).or_insert(1);
    }

    let reference_string = "rvbgyo";
    let mut new_input = String::new();

    for c in reference_string.chars() {
        new_input.push_str(&c.to_string().repeat(*map.get(&c).unwrap_or(&0)));
    }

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
        let data = ["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
        let expected: [usize; 4] = [32, 33, 55, 103];
        for (input, output) in data.iter().zip(expected) {
            assert_eq!(solve2(input), output);
        }
    }
}
