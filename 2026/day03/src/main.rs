//! # Solution for Advent of Code 2026 Day 3: Foggy Forest
//!
//! Ref: [Advent of Code 2026 Day 3](https://adventofcode.com/2026/day/3)
//!
use ahash::AHashSet;
use anyhow::Result;
use combinations::Combination;
use std::io::{self, Read};
use std::str::FromStr;

#[derive(thiserror::Error, Debug, PartialEq)]
enum FoggyForestError {
    #[error("bad character '{0}' for Foggy Forest map")]
    InvalidMapChar(char),
    #[error("too many rows")]
    TooManyRows(#[source] std::num::TryFromIntError),
    #[error("too many columns")]
    TooManyColumns(#[source] std::num::TryFromIntError),
    #[error("empty map")]
    Empty,
}

struct Input {
    trees: AHashSet<(i64, i64)>,
    max_col: i64,
    max_row: i64,
}
impl FromStr for Input {
    type Err = FoggyForestError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_char(ch: char, row: usize, col: usize) -> Result<Option<(i64, i64)>, FoggyForestError> {
            let row = i64::try_from(row).map_err(FoggyForestError::TooManyRows)?;
            let column = i64::try_from(col).map_err(FoggyForestError::TooManyColumns)?;
            match ch {
                '.' => Ok(None),
                '#' => Ok(Some((row, column))),
                _ => Err(FoggyForestError::InvalidMapChar(ch)),
            }
        }

        let trees: AHashSet<(i64, i64)> = s
            .lines()
            .enumerate()
            .flat_map(|(row, line)| {
                line.chars()
                    .enumerate()
                    .filter_map(move |(column, c)| parse_char(c, row, column).transpose())
            })
            .collect::<Result<_, _>>()?;

        let (max_row, max_col) = trees
            .iter()
            .copied()
            .reduce(|(r1, c1), (r2, c2)| (r1.max(r2), c1.max(c2)))
            .ok_or(FoggyForestError::Empty)?;

        Ok(Self {
            trees,
            max_col,
            max_row,
        })
    }
}

fn part1(input: &Input) -> i64 {
    let mut square_count = 0;
    for (top_row, left_col) in input.trees.iter().copied() {
        for right_col in (left_col + 1)..=input.max_col {
            if input.trees.contains(&(top_row, right_col)) {
                for bottom_row in (top_row + 1)..=input.max_row {
                    if input.trees.contains(&(bottom_row, right_col))
                        && input.trees.contains(&(bottom_row, left_col))
                        && bottom_row - top_row == right_col - left_col
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }
    square_count
}

fn part2(input: &Input) -> usize {
    let mut square_count = 0;
    let forest = input.trees.iter().copied().collect::<Vec<_>>();
    let pairs = Combination::new(&forest, 2);

    for pair in pairs {
        let &[tree1, tree2] = pair.as_slice() else {
            unreachable!()
        };

        // This is *ONE* edge of a potential square. If there _is_ a square, it will have four sides, so we'll count it
        // four times, eventually. We also have potential squares on either side of the edge.

        let delta_column = tree2.1 - tree1.1;
        let delta_row = tree2.0 - tree1.0;

        // the displacement vector v = (tree2 - tree1), then gets rotated 90 degrees in either direction (cw or ccw) and
        // then added to tree1 and tree2 to find the other points of the square

        let tree3_counterclockwise = (tree1.0 - delta_column, tree1.1 + delta_row);
        let tree4_counterclockwise = (tree2.0 - delta_column, tree2.1 + delta_row);

        let tree3_clockwise = (tree1.0 + delta_column, tree1.1 - delta_row);
        let tree4_clockwise = (tree2.0 + delta_column, tree2.1 - delta_row);

        if input.trees.contains(&tree3_clockwise) && input.trees.contains(&tree4_clockwise) {
            square_count += 1;
        }
        if input.trees.contains(&tree3_counterclockwise) && input.trees.contains(&tree4_counterclockwise) {
            square_count += 1;
        }
    }
    square_count >> 2
}

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut input = String::new();
    stdin.lock().read_to_string(&mut input)?;
    let input = input.parse::<Input>()?;

    let start_time = std::time::Instant::now();
    let part1 = part1(&input);
    let part2 = part2(&input);
    let elapsed = start_time.elapsed();

    println!("Part1: {part1}");
    println!("Part2: {part2}");
    println!("Time: {elapsed:?}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    static SAMPLE1: &str = indoc::indoc! {"
        #...#
        .....
        .....
        .....
        #...#
    "};
    static SAMPLE2: &str = indoc::indoc! {"
        .#..#
        .....
        .....
        .#..#
        .....
    "};
    static SAMPLE3: &str = indoc::indoc! {"
        .....
        .....
        .##..
        .##..
        .....
    "};
    static SAMPLE4: &str = indoc::indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "};
    static SAMPLE5: &str = indoc::indoc! {"
        #..#
        .##.
        .##.
        #..#
    "};

    #[test_case(SAMPLE1 => 1; "first sample")]
    #[test_case(SAMPLE2 => 1; "second sample")]
    #[test_case(SAMPLE3 => 1; "third sample")]
    #[test_case(SAMPLE4 => 1; "fourth sample")]
    #[test_case(SAMPLE5 => 2; "two square example 1")]
    #[test_case(indoc::indoc! {"
        #...#
        .....
        ..#.#
        .....
        #.#.#
    "} => 2; "two square example 2")]
    #[test_case(indoc::indoc! {"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "} => 2; "two square example 3")]
    #[test_case(indoc::indoc! {"
        .##..
        .##.#
        .....
        #.##.
        ..##.
    "} => 2; "two square example 4")]
    #[test_case(indoc::indoc! {"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    "} => 5; "five square example")]
    #[test_case(indoc::indoc! {"
        #####
        #####
        #####
        #####
        #####
    "} => 30; "thirty square example")]
    fn part1_sample(s: &str) -> i64 {
        part1(&s.parse::<Input>().unwrap())
    }

    #[test_case(indoc::indoc! {"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    "} => 196; "196 square example")]
    fn part2_sample(trees: &str) -> usize {
        part2(&trees.parse::<Input>().unwrap())
    }
}
