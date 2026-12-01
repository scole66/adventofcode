//! # Solution for Advent of Code 2026 Day 1: Dusty Shed
//!
//! Ref: [Advent of Code 2026 Day 1](https://adventofcode.com/2026/day/1)
//!
//! This problem is essentially just a counting problem, so a `HashMap` is used to count "id codes" as they come in.
use ahash::AHashMap;
use anyhow::Result;
use std::io::{self, Read};
use std::str::FromStr;

/// All the possible errors
#[derive(thiserror::Error, Debug)]
enum DustyShedError {
    #[error("too few id codes in input")]
    TooFewIdCodes,
    #[error("bad id code `{0}`")]
    BadIdCode(#[from] std::num::ParseIntError),
    #[error("top three most common is ambiguous")]
    AmbiguousTopThree,
    #[error("bottom three most common is ambiguous")]
    AmbiguousBottomThree,
    #[error("id codes are too large")]
    Overflow,
}

/// The Id Code from the input.
///
/// It's essentially just a u64, but I wanted a different name for it so I wouldn't be confuse the id fields with the
/// counter fields.
#[derive(Debug, Hash, PartialEq, Eq)]
struct IdCode {
    code: u64,
}
impl From<u64> for IdCode {
    fn from(value: u64) -> Self {
        Self { code: value }
    }
}
impl FromStr for IdCode {
    type Err = DustyShedError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.trim()
            .parse::<u64>()
            .map_err(DustyShedError::BadIdCode)
            .map(IdCode::from)
    }
}

/// Contains the "Counter" hashmap generated from the input id list.
#[derive(Debug)]
struct Input {
    type_counts: AHashMap<IdCode, usize>,
}
impl FromIterator<IdCode> for Input {
    fn from_iter<I: IntoIterator<Item = IdCode>>(iter: I) -> Self {
        let mut counter = AHashMap::new();
        for item in iter {
            if let Some(counted) = counter.get_mut(&item) {
                *counted += 1;
            } else {
                counter.insert(item, 1);
            }
        }
        Self { type_counts: counter }
    }
}
impl FromStr for Input {
    type Err = DustyShedError;

    fn from_str(s: &str) -> Result<Self, DustyShedError> {
        s.lines().map(str::parse::<IdCode>).collect::<Result<Self, _>>()
    }
}

/// Part 1: Finds the three most common id codes, and multiplies them together.
fn part1(input: &Input) -> Result<u64, DustyShedError> {
    let mut count_values = input.type_counts.iter().collect::<Vec<_>>();
    count_values.sort_by_key(|z| z.1);
    count_values.reverse();

    let discovered_id_count = count_values.len();

    if discovered_id_count < 3 {
        Err(DustyShedError::TooFewIdCodes)
    } else if discovered_id_count > 3 && count_values[2].1 == count_values[3].1 {
        Err(DustyShedError::AmbiguousTopThree)
    } else {
        count_values[0]
            .0
            .code
            .checked_mul(count_values[1].0.code)
            .and_then(|val| val.checked_mul(count_values[2].0.code))
            .ok_or(DustyShedError::Overflow)
    }
}

// Part 2: Finds the three least common id codes, and multiplies them together.
fn part2(input: &Input) -> Result<u64, DustyShedError> {
    let mut count_values = input.type_counts.iter().collect::<Vec<_>>();
    count_values.sort_by_key(|z| z.1);

    let discovered_id_count = count_values.len();

    if discovered_id_count < 3 {
        Err(DustyShedError::TooFewIdCodes)
    } else if discovered_id_count > 3 && count_values[2].1 == count_values[3].1 {
        Err(DustyShedError::AmbiguousBottomThree)
    } else {
        count_values[0]
            .0
            .code
            .checked_mul(count_values[1].0.code)
            .and_then(|val| val.checked_mul(count_values[2].0.code))
            .ok_or(DustyShedError::Overflow)
    }
}

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut input = String::new();
    stdin.lock().read_to_string(&mut input)?;
    let input = input.parse::<Input>()?;

    let start_time = std::time::Instant::now();
    let part1 = part1(&input)?;
    let part2 = part2(&input)?;
    let elapsed = start_time.elapsed();

    println!("Part1: {part1}");
    println!("Part2: {part2}");
    println!("Time: {elapsed:?}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    static SAMPLE: &str = indoc::indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn part1_sample() {
        assert_eq!(part1(&SAMPLE.parse::<Input>().unwrap()).unwrap(), 186_276);
    }

    #[test]
    fn part2_sample() {
        assert_eq!(part2(&SAMPLE.parse::<Input>().unwrap()).unwrap(), 193_050);
    }
}
