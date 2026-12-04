//! # Solution for Advent of Code 2023 Day 8: Haunted Wasteland
//!
//! Ref: [Advent of Code 2023 Day 8](https://adventofcode.com/2023/day/8)
//!
use ahash::AHashMap;
use anyhow::{anyhow, bail, Error, Result};
use once_cell::sync::Lazy;
use regex::Regex;
use std::fmt::Debug;
use std::io::{self, Read};
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash)]
enum Step {
    Left,
    Right,
}

impl TryFrom<char> for Step {
    type Error = Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'L' => Ok(Self::Left),
            'R' => Ok(Self::Right),
            _ => Err(anyhow!("Bad Step character {value}")),
        }
    }
}

#[derive(Hash, PartialEq, Eq, Clone)]
struct Id(String);

impl Debug for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl Id {
    fn is_terminator(&self) -> bool {
        self.0.ends_with('Z')
    }
    fn is_start(&self) -> bool {
        self.0.ends_with('A')
    }
}

#[derive(Debug, Hash, Clone, PartialEq, Eq)]
struct Instruction {
    left: Id,
    right: Id,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    id: Id,
    left: Id,
    right: Id,
}

impl FromStr for Node {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static NODE_PATTERN: Lazy<Regex> =
            Lazy::new(|| Regex::new(r"^(?<id>[^ ]{3}) = \((?<left>[^ ]{3}), (?<right>[^ ]{3})\)$").unwrap());
        let caps = NODE_PATTERN.captures(s).ok_or_else(|| anyhow!("Bad node: {s}"))?;
        let id = caps.name("id").unwrap().as_str();
        let left = caps.name("left").unwrap().as_str();
        let right = caps.name("right").unwrap().as_str();
        Ok(Node {
            id: Id(String::from(id)),
            left: Id(String::from(left)),
            right: Id(String::from(right)),
        })
    }
}

#[derive(Debug)]
struct Input {
    instructions: Vec<Step>,
    network: AHashMap<Id, Instruction>,
}

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let instructions = lines
            .next()
            .ok_or_else(|| anyhow!("Blank input"))?
            .chars()
            .map(Step::try_from)
            .collect::<Result<Vec<_>>>()?;
        let blank = lines
            .next()
            .ok_or_else(|| anyhow!("Missing content after instructions"))?;
        if !blank.is_empty() {
            bail!("Line after instructions must be blank");
        }
        let network = lines
            .map(|line| {
                let node = line.parse::<Node>()?;
                Ok((
                    node.id,
                    Instruction {
                        left: node.left,
                        right: node.right,
                    },
                ))
            })
            .collect::<Result<AHashMap<_, _>>>()?;
        Ok(Input { instructions, network })
    }
}

impl Input {
    fn walk(&self) -> usize {
        let mut current = Id("AAA".to_string());
        let mut steps = 0;
        let mut instructions = self.instructions.iter().copied().cycle();
        while current.0 != "ZZZ" {
            let instr = instructions.next().unwrap();
            let node = self.network.get(&current).unwrap();
            current = match instr {
                Step::Left => node.left.clone(),
                Step::Right => node.right.clone(),
            };
            steps += 1;
        }
        steps
    }

    fn ghostwalk_analyze(&self, start: Id) -> Result<usize> {
        let mut instructions = self.instructions.iter().copied().enumerate().cycle();
        let mut cache = AHashMap::<(Id, (usize, Step)), (usize, Id)>::new();
        let mut loop_found = false;
        let mut state = (start, instructions.next().unwrap());
        let mut step_number = 0usize;
        let mut hits = Vec::new();

        while !loop_found {
            let ptr_next = self.network.get(&state.0).unwrap();
            let next_id = match &state.1 .1 {
                Step::Left => ptr_next.left.clone(),
                Step::Right => ptr_next.right.clone(),
            };

            if cache.contains_key(&state) {
                loop_found = true;
            } else {
                if state.0.is_terminator() {
                    hits.push(step_number);
                }
                cache.insert(state, (step_number, next_id.clone()));
                state = (next_id, instructions.next().unwrap());
                step_number += 1;
            }
        }
        let cycle_start = cache.get(&state).unwrap().0;
        let cycle_length = step_number - cycle_start;
        let (transient_hits, cycle_hits) = hits.split_at(hits.partition_point(|&t| t < cycle_start));

        if cycle_hits.is_empty() {
            bail!("No terminations in cycle");
        }

        let gaps = cycle_hits
            .iter()
            .enumerate()
            .map(|(index, value)| {
                cycle_hits
                    .get(index + 1)
                    .copied()
                    .unwrap_or(cycle_hits[0] + cycle_length)
                    - *value
            })
            .collect::<Vec<_>>();
        let gaps_valid = gaps.iter().all(|gap| *gap == cycle_hits[0]);

        if !gaps_valid {
            bail!("Unsupported: inconsistent termination periods");
        }
        let z_encounter_period = gaps[0];
        let first_z_encounter = cycle_hits[0];

        if !transient_hits.is_empty() {
            bail!("Unsupported: terminations prior to cycle start");
        }

        if first_z_encounter != z_encounter_period {
            bail!("Unsupported: termination at inconvenient location");
        }

        Ok(z_encounter_period)
    }

    fn ghostwalk(&self) -> Result<usize> {
        let mut periods = self
            .network
            .keys()
            .filter(|&item| item.is_start())
            .map(|item| self.ghostwalk_analyze(item.clone()));

        let first = periods.next().ok_or(anyhow!("No starting nodes"))??;

        periods.try_fold(first, |acc, period| Ok(num_integer::lcm(acc, period?)))
    }
}

fn part1(input: &Input) -> usize {
    input.walk()
}

fn part2(input: &Input) -> Result<usize> {
    input.ghostwalk()
}

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut input = String::new();
    stdin.lock().read_to_string(&mut input)?;
    let input = input.parse::<Input>()?;

    println!("Part1: {}", part1(&input));
    println!("Part2: {}", part2(&input)?);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    static SAMPLE: &str = indoc::indoc! {"
        RL

        AAA = (BBB, CCC)
        BBB = (DDD, EEE)
        CCC = (ZZZ, GGG)
        DDD = (DDD, DDD)
        EEE = (EEE, EEE)
        GGG = (GGG, GGG)
        ZZZ = (ZZZ, ZZZ)
    "};

    static SAMPLE2: &str = indoc::indoc! {"
        LLR

        AAA = (BBB, BBB)
        BBB = (AAA, ZZZ)
        ZZZ = (ZZZ, ZZZ)
    "};

    #[test_case(SAMPLE => 2)]
    #[test_case(SAMPLE2 => 6)]
    fn part1_sample(sample: &str) -> usize {
        let input = sample.parse::<Input>().unwrap();
        part1(&input)
    }

    static SAMPLE3: &str = indoc::indoc! {"
        LR

        11A = (11B, XXX)
        11B = (XXX, 11Z)
        11Z = (11B, XXX)
        22A = (22B, XXX)
        22B = (22C, 22C)
        22C = (22Z, 22Z)
        22Z = (22B, 22B)
        XXX = (XXX, XXX)
    "};

    #[test]
    fn part2_sample() {
        let input = SAMPLE3.parse::<Input>().unwrap();
        assert_eq!(part2(&input).unwrap(), 6);
    }

    #[test_case(SAMPLE3, "11A" => 2; "11A example")]
    #[test_case(SAMPLE3, "22A" => 3; "22A example")]
    fn info(input: &str, start: &str) -> usize {
        let input = input.parse::<Input>().unwrap();
        let id = Id(start.into());
        input.ghostwalk_analyze(id).unwrap()
    }
}
