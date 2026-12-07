use std::collections::HashSet;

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
    let grid: Vec<Vec<char>> = data.lines().map(|line| line.chars().collect()).collect();
    assert!(grid.len() == grid[0].len());

    let max_index = grid[0].len() - 1;
    let mut square_count = 0;

    // Scan the grid until we get a hit
    for i in 0..=max_index {
        for j in 0..=max_index {
            if grid[i][j] == '#' {
                // scan out from the hit to see if there is a match
                for x in 1..=max_index {
                    // index offset bounds check
                    if i + x > max_index || j + x > max_index {
                        break;
                    }

                    // same row further down
                    if grid[i][j + x] == '#' &&
                        // same column further down
                        grid[i + x][j] == '#' &&
                        // same column/row mirror
                        grid[i + x][j + x] == '#'
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }
    square_count
}

fn solve2(data: &str) -> usize {
    // Same as part 1, but when we scan forward with an index we have to check the entire
    // column. Then if anything is hit in that column, we record its rotation offset and
    // check other squares at mirrored points.
    let grid: Vec<Vec<char>> = data.lines().map(|line| line.chars().collect()).collect();
    assert!(grid.len() == grid[0].len());

    type Square = [(usize, usize); 4];
    let mut squares: HashSet<Square> = HashSet::new();
    let max_index = grid[0].len() - 1;
    let mut square_count = 0;

    // Scan the grid until we get a hit
    for i in 0..=max_index {
        for j in 0..=max_index {
            if grid[i][j] == '#' {
                // scan out from the hit to see if there is a match
                for x in 1..=max_index {
                    // index offset bounds check
                    if i + x > max_index || j + x > max_index {
                        break;
                    }

                    // same row further down
                    if grid[i][j + x] == '#' &&
                        // same column further down
                        grid[i + x][j] == '#' &&
                        // same column/row mirror
                        grid[i + x][j + x] == '#'
                    {
                        let mut square = [(i, j), (i, j + x), (i + x, j), (i + x, j + x)];
                        square.sort();
                        if squares.insert(square) {
                            square_count += 1;
                            println!("norm - {:?}", square);
                        }
                    }

                    // Scan entire column for rotation offset
                    for y in 0..=max_index {
                        // don't rotate the row we are on
                        if y == i {
                            continue;
                        }
                        // i = 1
                        // y = 2
                        // rot_offset = -1
                        // j = 4
                        // bl = 3
                        // x = 2
                        // cx = 4
                        // cy = 5
                        let rot_offset = i as isize - y as isize;
                        let bot_left_shift = j as isize + rot_offset;
                        let corner_x_shift = i as isize + x as isize - rot_offset;
                        let corner_y_shift = j as isize + x as isize + rot_offset;

                        if (bot_left_shift < 0 || bot_left_shift > max_index as isize)
                            || (corner_x_shift < 0 || corner_x_shift > max_index as isize)
                            || (corner_y_shift < 0 || corner_y_shift > max_index as isize)
                        {
                            break;
                        }

                        if grid[y][j + x] == '#'
                            && grid[i + x][bot_left_shift as usize] == '#'
                            && grid[corner_x_shift as usize][corner_y_shift as usize] == '#'
                        {
                            let mut square = [
                                (i, j),
                                (y, j + x),
                                (i + x, bot_left_shift as usize),
                                (corner_x_shift as usize, corner_y_shift as usize),
                            ];
                            println!("found square - {:?}", square);
                            square.sort();
                            if squares.insert(square) {
                                square_count += 1;
                                println!("rot - {:?}", square);
                            }
                        }
                    }
                }
            }
        }
    }
    println!("total - {:?}", squares);
    square_count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_test_cases_p1<'a>() -> impl Iterator<Item = (&'a str, usize)> {
        let test_data: &str = include_str!("../data/test");
        let test_result: [usize; 10] = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];

        test_data.split("\n\n").zip(test_result)
    }

    fn build_test_cases_p2<'a>() -> impl Iterator<Item = (&'a str, usize)> {
        let test_data: &str = include_str!("../data/test2");
        let test_result: [usize; 6] = [1, 1, 1, 1, 6, 6];

        test_data.split("\n\n").zip(test_result)
    }

    #[test]
    fn part1() {
        for (test, expected) in build_test_cases_p1() {
            assert_eq!(solve1(test), expected, "Failed for test case: \n\n{test}\n");
        }
    }

    #[test]
    fn square_grid() {
        for (data, _) in build_test_cases_p1() {
            let grid: Vec<Vec<char>> = data.lines().map(|line| line.chars().collect()).collect();
            assert!(grid.len() == grid[0].len());
        }
    }

    #[test]
    fn part2() {
        for (test, expected) in build_test_cases_p2() {
            assert_eq!(solve2(test), expected, "Failed for test case: \n\n{test}\n");
        }
    }

    #[test]
    fn random() {
        let data = r".....
..#..
....#
.#...
...#.";
            assert_eq!(solve2(data), 1, "Failed for test case: \n\n{data}\n");
            
       

    }
}
