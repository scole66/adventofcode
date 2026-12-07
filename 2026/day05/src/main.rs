//! # Solution for Advent of Code 2026 Day 5: Rhythmic Factory
//!
//! Ref: [Advent of Code 2026 Day 5](https://adventofcode.com/2026/day/5)
//!
use ahash::AHashSet;
use anyhow::Result;
use std::collections::VecDeque;
use std::io::{self, Read};
use std::iter::once;
use std::str::FromStr;

#[derive(thiserror::Error, Debug, PartialEq)]
enum RhythmicFactoryError {
    #[error("malformed button: {0}")]
    MalformedButton(String),
    #[error("integer too large {0}")]
    IntegerTooLarge(String, #[source] std::num::ParseIntError),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Button {
    Digit(u8),
    Multiply(u64),
    Divide(u64),
    Replace { from: u8, to: u8 },
    Octal,
    Back,
}

impl FromStr for Button {
    type Err = RhythmicFactoryError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let malformed = || RhythmicFactoryError::MalformedButton(s.to_owned());

        let inner = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(malformed)?;

        let parse_integer = |s: &str| {
            if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
                return Err(malformed());
            }
            s.parse::<u64>()
                .map_err(|e| RhythmicFactoryError::IntegerTooLarge(s.to_owned(), e))
        };

        match inner.as_bytes() {
            [digit @ b'0'..=b'9'] => Ok(Self::Digit(digit - b'0')),
            [b'*', ..] => parse_integer(&inner[1..]).map(Self::Multiply),
            [b'/', ..] => parse_integer(&inner[1..]).map(Self::Divide),
            [from @ b'0'..=b'9', b'-', b'>', to @ b'0'..=b'9'] => Ok(Self::Replace {
                from: from - b'0',
                to: to - b'0',
            }),
            b"oct" => Ok(Self::Octal),
            b"bksp" => Ok(Self::Back),
            _ => Err(malformed()),
        }
    }
}

struct Input(Vec<Button>);
impl FromStr for Input {
    type Err = RhythmicFactoryError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.trim()
            .split(' ')
            .map(Button::from_str)
            .collect::<Result<Vec<_>, Self::Err>>()
            .map(Self)
    }
}

struct Machine(Vec<u8>);
impl Machine {
    fn new() -> Self {
        Machine(vec![0])
    }

    fn display_value(&self) -> u64 {
        self.0.iter().fold(0, |accum, value| accum * 10 + u64::from(*value))
    }

    fn set_value(&mut self, mut value: u64) {
        self.0.clear();
        loop {
            self.0.push((value % 10) as u8);
            value /= 10;

            if value == 0 {
                break;
            }
        }
        self.0.reverse();
    }

    fn replace(&mut self, from: u8, to: u8) {
        for chref in &mut self.0 {
            if *chref == from {
                *chref = to;
            }
        }
    }

    fn octal(&mut self) {
        let probe = format!("{:o}", self.display_value())
            .bytes()
            .map(|b| b - b'0')
            .collect::<Vec<_>>();
        if probe.len() <= 4 {
            self.0 = probe;
        }
    }

    fn back(&mut self) {
        if self.0.len() > 1 {
            self.0.pop();
        } else {
            self.0.clear();
            self.0.push(0);
        }
    }

    fn respond(&mut self, b: &Button) {
        match b {
            Button::Digit(d) => match self.0.as_slice() {
                &[0] => {
                    self.0[0] = *d;
                }
                _ => {
                    if self.0.len() < 4 {
                        self.0.push(*d);
                    }
                }
            },
            Button::Multiply(val) => {
                let probe = self.display_value() * *val;
                if probe <= 9999 {
                    self.set_value(probe);
                }
            }
            Button::Divide(val) => self.set_value(self.display_value() / *val),
            Button::Replace { from, to } => self.replace(*from, *to),
            Button::Octal => self.octal(),
            Button::Back => self.back(),
        }
    }
}

impl Input {
    fn search(&self, max_cycles: Option<usize>) -> Vec<u64> {
        let mut found = AHashSet::new();
        let mut queue: VecDeque<Vec<Button>> = VecDeque::new();

        // Enqueue the root (the 'no button presses') list
        queue.push_back(vec![]);

        // get a work item and then...
        while let Some(work_item) = queue.pop_front() {
            // run the work item (a list of button presses) through a machine
            let mut m = Machine::new();
            for b in &work_item {
                m.respond(b);
            }

            // Only explore previously unseen values.
            if !found.insert(m.display_value()) {
                continue;
            }

            // If we don't have a cycle limit, or if we haven't reached the cycle limit, queue new work items which
            // are _this_ work item plus each of the possible buttons
            if max_cycles.is_none_or(|max| work_item.len() < max) {
                for b in &self.0 {
                    queue.push_back(work_item.iter().chain(once(b)).copied().collect());
                }
            }
        }
        // We've run out of work items; so we've found all the possible values
        found.into_iter().collect()
    }
}

fn part1(input: &Input) -> u64 {
    let numbers = input.search(Some(3));
    numbers.iter().sum()
}

fn part2(input: &Input) -> u64 {
    let numbers = input.search(None);
    numbers.iter().sum()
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

    #[test_case("[oct]" => Ok(Button::Octal))]
    #[test_case("[bksp]" => Ok(Button::Back))]
    #[test_case("[7]" => Ok(Button::Digit(7)))]
    #[test_case("[*8]" => Ok(Button::Multiply(8)))]
    #[test_case("[*718]" => Ok(Button::Multiply(718)))]
    #[test_case("[/2]" => Ok(Button::Divide(2)))]
    #[test_case("[1->5]" => Ok(Button::Replace{ from: 1, to: 5 }))]
    #[test_case("[blue]" => Err(RhythmicFactoryError::MalformedButton(String::from("[blue]"))))]
    #[test_case("[*999999999999999999999999999999]" => matches Err(RhythmicFactoryError::IntegerTooLarge(..)))]
    #[test_case("[9]" => Ok(Button::Digit(9)))]
    #[test_case("[8->9]" => Ok(Button::Replace{from:8,to:9}))]
    #[test_case("[9->0]" => Ok(Button::Replace{from:9,to:0}))]
    fn button_parse(s: &str) -> Result<Button, RhythmicFactoryError> {
        s.parse::<Button>()
    }

    static SAMPLE: &str = indoc::indoc! {"
        [9] [*9] [/2] [1->9] [oct] [bksp]
    "};

    #[test]
    fn part1_sample() {
        assert_eq!(part1(&SAMPLE.parse::<Input>().unwrap()), 4268);
    }

    #[test]
    fn part2_sample() {
        assert_eq!(part2(&SAMPLE.parse::<Input>().unwrap()), 35_332_647);
    }

    #[test_case(81, "[9]" => 819)]
    #[test_case(81, "[bksp]" => 8)]
    fn respond(current: u64, buttons: &str) -> u64 {
        let mut m = Machine::new();
        m.set_value(current);
        for b in buttons.split(' ').map(|b| b.parse::<Button>().unwrap()) {
            m.respond(&b);
        }
        m.display_value()
    }
}
