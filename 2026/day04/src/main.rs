//! # Solution for Advent of Code 2026 Day 4: Perilous Pier
//!
//! Ref: [Advent of Code 2026 Day 4](https://adventofcode.com/2026/day/4)
//!
use anyhow::Result;
use std::io::{self, Read};
use std::str::FromStr;

#[derive(thiserror::Error, Debug, PartialEq)]
enum PerilousPierError {
    #[error("invalid bar code character {0}")]
    InvalidBarCodeChar(char),
}

struct BarCode(String);
impl FromStr for BarCode {
    type Err = PerilousPierError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.chars()
            .map(|c| {
                if "roygbv?".contains(c) {
                    Ok(c)
                } else {
                    Err(PerilousPierError::InvalidBarCodeChar(c))
                }
            })
            .collect::<Result<String, _>>()
            .map(Self)
    }
}
struct Input(Vec<BarCode>);
impl FromStr for Input {
    type Err = PerilousPierError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.lines()
            .map(str::parse::<BarCode>)
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }
}

impl BarCode {
    fn printer_instructions(&self) -> String {
        (1..=self.0.len())
            .find_map(|len| self.generate_instructions(len))
            .unwrap_or_default()
    }

    fn generate_instructions(&self, cycle_length: usize) -> Option<String> {
        let mut instrs: Vec<Option<char>> = vec![None; cycle_length];
        for (ch, slot) in self.0.chars().zip((0..cycle_length).cycle()) {
            if ch == '?' {
                continue;
            }
            match &mut instrs[slot] {
                instruction @ None => *instruction = Some(ch),
                Some(instruction) if ch == *instruction => {}
                Some(_) => {
                    return None;
                }
            }
        }
        Some(instrs.iter().map(|item| item.unwrap_or('?')).collect())
    }
}

fn part1(input: &Input) -> usize {
    input.0.iter().map(BarCode::printer_instructions).map(|s| s.len()).sum()
}

fn part2(input: &Input) -> usize {
    BarCode(input.0.iter().map(|bc| bc.0.as_str()).collect::<String>())
        .printer_instructions()
        .len()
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

    static SAMPLE: &str = indoc::indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "};

    #[test_case("rgbrgbrgbr" => "rgb")]
    #[test_case("?rv" => "vr")]
    #[test_case("o??v???y" => "o?yv?")]
    #[test_case("??bg?v??" => "?vbg")]
    #[test_case("??b?????" => "b")]
    #[test_case("???" => "?")]
    #[test_case("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r" => "rrovbrgog?yy?vro"; "part 2")]
    fn barcode_program(out: &str) -> String {
        BarCode(out.into()).printer_instructions()
    }

    #[test]
    fn part1_sample() {
        assert_eq!(part1(&SAMPLE.parse::<Input>().unwrap()), 16);
    }
}
