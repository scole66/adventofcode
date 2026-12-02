//! # Solution for Advent of Code 2026 Day 2: Fulminating Farmland
//!
//! Ref: [Advent of Code 2026 Day 2](https://adventofcode.com/2026/day/2)
//!
use anyhow::Result;
use std::cmp::Reverse;
use std::io::{self, Read};
use std::str::FromStr;

// roygbv
// ==>
// r: 0
// o: 1
// y: 2
// g: 3
// b: 4
// v: 5

#[derive(thiserror::Error, Debug, PartialEq)]
enum FulminatingFarmlandError {
    #[error("character '{0}' was not one of the colors 'roygbv'")]
    ImproperColor(char),
}

struct AsDigits(Vec<i64>);
impl FromStr for AsDigits {
    type Err = FulminatingFarmlandError;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        Ok(Self(
            s.chars()
                .map(|c| match c {
                    'r' => Ok(0),
                    'o' => Ok(1),
                    'y' => Ok(2),
                    'g' => Ok(3),
                    'b' => Ok(4),
                    'v' => Ok(5),
                    _ => Err(FulminatingFarmlandError::ImproperColor(c)),
                })
                .collect::<Result<Vec<_>, _>>()?,
        ))
    }
}

fn part1(digits: &AsDigits) -> i64 {
    let mut current = 0;
    let mut chunk_count = 0;
    for &next in &digits.0 {
        if next <= current {
            chunk_count += 1;
        }
        current = next;
    }
    chunk_count * 6 + current
}

fn part2(digits: AsDigits) -> i64 {
    let mut d = digits.0;
    d.sort_by_key(|&item| Reverse(if item == 0 { 6 } else { item }));
    part1(&AsDigits(d))
}

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut input = String::new();
    stdin.lock().read_to_string(&mut input)?;
    let input = input.trim();
    let digits = input.parse::<AsDigits>()?;

    let start_time = std::time::Instant::now();
    let part1 = part1(&digits);
    let part2 = part2(digits);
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

    #[test_case("obbvb" => 16; "obbvb")]
    #[test_case("roygbv" => 11; "roygbv")]
    #[test_case("vbgyor" => 30; "vbgyor")]
    #[test_case("vvvvvv" => 35; "vvvvvv")]
    fn part1_sample(program: &str) -> i64 {
        let digits = program.parse::<AsDigits>().unwrap();
        part1(&digits)
    }

    #[test_case("rybryb" => 32; "rybryb")]
    #[test_case("vrvbvg" => 33; "vrvbvg")]
    #[test_case("groovyyoyo" => 55; "groovyyoyo")]
    #[test_case("roygbvroygbvroygbv" => 103; "roygbvroygbvroygbv")]
    fn part2_sample(program: &str) -> i64 {
        let digits = program.parse::<AsDigits>().unwrap();
        part2(digits)
    }
}
