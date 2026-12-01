//! # Solution for Advent of Code 2026 Day 1: Dusty Shed
//!
//! Ref: [Advent of Code 2026 Day 1](https://adventofcode.com/2026/day/1)
//!
//! This problem is essentially just a counting problem, so a `Counter` is used to count "id codes" as they come in.
use anyhow::Result;
use counter::Counter;
use std::io::{self, Read};
use std::str::FromStr;

/// All the possible errors
#[derive(thiserror::Error, Debug, PartialEq)]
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
#[derive(Debug, Hash, PartialEq, Eq, Copy, Clone, PartialOrd, Ord)]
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
    type_counts: Vec<(IdCode, usize)>,
}
impl FromIterator<IdCode> for Input {
    fn from_iter<I: IntoIterator<Item = IdCode>>(iter: I) -> Self {
        let type_counts = iter.into_iter().collect::<Counter<_>>().most_common_ordered();
        Self { type_counts }
    }
}
impl FromStr for Input {
    type Err = DustyShedError;

    fn from_str(s: &str) -> Result<Self, DustyShedError> {
        s.lines().map(str::parse::<IdCode>).collect::<Result<Self, _>>()
    }
}

#[derive(Copy, Clone, PartialEq)]
enum TopOrBottom {
    Top,
    Bottom,
}

fn calculate(input: &Input, style: TopOrBottom) -> Result<u64, DustyShedError> {
    let (a, b, c) = match (style, input.type_counts.as_slice()) {
        (TopOrBottom::Top, [a, b, c, rest @ ..]) => {
            if rest.first().is_some_and(|d| d.1 == c.1) {
                return Err(DustyShedError::AmbiguousTopThree);
            }
            (a, b, c)
        }
        (TopOrBottom::Bottom, [rest @ .., c, b, a]) => {
            if rest.last().is_some_and(|d| d.1 == c.1) {
                return Err(DustyShedError::AmbiguousBottomThree);
            }
            (a, b, c)
        }
        _ => {
            return Err(DustyShedError::TooFewIdCodes);
        }
    };

    a.0.code
        .checked_mul(b.0.code)
        .and_then(|val| val.checked_mul(c.0.code))
        .ok_or(DustyShedError::Overflow)
}

/// Part 1: Finds the three most common id codes, and multiplies them together.
fn part1(input: &Input) -> Result<u64, DustyShedError> {
    calculate(input, TopOrBottom::Top)
}

/// Part 2: Finds the three least common id codes, and multiplies them together.
fn part2(input: &Input) -> Result<u64, DustyShedError> {
    calculate(input, TopOrBottom::Bottom)
}

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut input = String::new();
    stdin.lock().read_to_string(&mut input)?;

    let start_time = std::time::Instant::now();
    let input = input.parse::<Input>()?;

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
    use std::assert_matches;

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

    #[test]
    fn too_few_items() {
        assert_eq!(
            part1(&"10\n20".parse::<Input>().unwrap()).unwrap_err(),
            DustyShedError::TooFewIdCodes
        );
    }

    #[test]
    fn ambiguous_top() {
        assert_eq!(
            part1(
                &"10\n10\n10\n20\n20\n30\n30\n30\n3\n3\n5\n9\n333\n"
                    .parse::<Input>()
                    .unwrap()
            )
            .unwrap_err(),
            DustyShedError::AmbiguousTopThree
        );
    }

    #[test]
    fn ambiguous_bottom() {
        assert_eq!(
            part2(&"10\n20\n20\n30\n30\n30\n3\n3\n5\n9\n333\n".parse::<Input>().unwrap()).unwrap_err(),
            DustyShedError::AmbiguousBottomThree
        );
    }

    #[test]
    fn overflow() {
        assert_eq!(
            part1(&"9223372036854775807\n100000\n100223\n".parse::<Input>().unwrap()).unwrap_err(),
            DustyShedError::Overflow
        );
    }

    #[test]
    fn bad_codes() {
        assert_matches!(
            &"blue\ngreen\n".parse::<Input>().unwrap_err(),
            DustyShedError::BadIdCode(_)
        );
    }
}
