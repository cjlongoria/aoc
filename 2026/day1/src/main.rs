use std::{cmp::Reverse, collections::HashMap};
use clap::{Parser, ValueEnum};

#[derive(Parser)]
struct Args {
    #[arg(value_enum)]
    part: Part,

    #[arg(short, long)]
    test: bool,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Part {
    P1,
    P2,
}

fn main() {
    let args = Args::parse();
    let data = match args.test {
        true => include_str!("../data/test"),
        false => include_str!("../data/data"),
    };

    println!("ans: {}", solve(data, args.part));
}

fn solve(data: &str, part: Part) -> usize {
    let mut map: HashMap<usize,usize> = HashMap::new();

    for data_point in data.lines() {
        let id = data_point.parse().unwrap();
        map.entry(id).and_modify(|id| *id += 1).or_default();
    }

    let mut list = map.iter().collect::<Vec<_>>();
    match part {
        Part::P1 => list.sort_by_key(|k| Reverse(k.1)),
        Part::P2 => list.sort_by_key(|k| k.1),
    }
    let (top_3, _): (Vec<usize>, Vec<usize>)= list.into_iter().take(3).unzip();

    top_3.iter().product()
}

