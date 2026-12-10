//! # Solution for Advent of Code 2026 Day 6: Obscured Airfield
//!
//! Ref: [Advent of Code 2026 Day 6](https://adventofcode.com/2026/day/6)
//!
use ahash::{AHashMap, AHashSet};
use anyhow::Result;
use std::io::{self, Read};
use std::str::FromStr;
use nalgebra as na;
use na::Matrix3;

#[derive(thiserror::Error, Debug, PartialEq)]
enum ObscuredAirfieldError {
    #[error("malformed node id ({0})")]
    MalformedNodeId(String, #[source] std::num::ParseIntError),
    #[error("malformed line ({0})")]
    MalformedLine(String),
    #[error("duplicated node id {0}")]
    DuplicateNodeIds(u64),
    #[error("four corners expected, found {0}")]
    BadCornerCount(usize),
    #[error("edge count should be divisible by four, had {0}")]
    BadEdgeCount(usize),
    #[error("edge/corner data somehow inconsistent")]
    BadlyConnectedEdgesAndCorners,
    #[error("not enough lights in the middle")]
    TooFewInteriors,
    #[error("unsupported: nodes don't form a square")]
    NonSquare,
    #[error("unsupported: square has an even size")]
    SizeNotOdd,
    #[error("grid is missing id 1, 2, or 3")]
    IdMissing,
    #[error("a u64 doesn't fit in a usize")]
    IntegerTooLarge(#[source] std::num::TryFromIntError),
    #[error("Node missing from the middle of the graph")]
    MissingMiddle,
    #[error("Node links malformed in the interior of the graph")]
    MissingInterior,
    #[error("Too many links (thus ambiguous) in the interior")]
    AmbiguousInterior,
    #[error("No transformation found for input restrictions")]
    NoTransformations,
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
struct NodeId(u64);
impl FromStr for NodeId {
    type Err = ObscuredAirfieldError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<u64>()
            .map_err(|e| ObscuredAirfieldError::MalformedNodeId(s.to_owned(), e))
            .map(Self)
    }
}

#[derive(Debug, Clone)]
struct InputLink {
    id: NodeId,
    links: Vec<NodeId>,
}
impl FromStr for InputLink {
    type Err = ObscuredAirfieldError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let malformed = || ObscuredAirfieldError::MalformedLine(s.to_owned());
        let (node, links) = s.split_once('-').ok_or_else(malformed)?;
        let node_id = node.parse::<NodeId>()?;
        let link_list = links
            .split(',')
            .map(str::parse::<NodeId>)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            id: node_id,
            links: link_list,
        })
    }
}

#[derive(Debug, Clone)]
struct Input(Vec<InputLink>);
impl FromStr for Input {
    type Err = ObscuredAirfieldError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.lines()
            .map(str::parse::<InputLink>)
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }
}

impl Input {
    fn validate(&self) -> Result<(), ObscuredAirfieldError> {
        // node ids on the left of the `-` should be unique.
        let mut node_ids = AHashSet::new();
        for il in &self.0 {
            if !node_ids.insert(il.id) {
                return Err(ObscuredAirfieldError::DuplicateNodeIds(il.id.0));
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
struct Grid {
    nodes: AHashMap<(i64, i64), NodeId>,
    size: i64,
}

#[derive(Debug, Default, Clone)]
struct Network(AHashMap<NodeId, AHashSet<NodeId>>);

impl Network {
    fn connect(&mut self, a: NodeId, b: NodeId) {
        self.0.entry(a).or_default().insert(b);
        self.0.entry(b).or_default().insert(a);
    }

    fn form_grid(&self) -> Result<Grid, ObscuredAirfieldError> {
        const DELTAS: &[(i64, i64)] = &[(1, 0), (0, 1), (-1, 0), (0, -1)];

        let mut corners = self
            .0
            .iter()
            .filter(|(_, value)| value.len() == 2)
            .map(|(key, _)| key)
            .copied()
            .collect::<AHashSet<_>>();
        if corners.len() != 4 {
            return Err(ObscuredAirfieldError::BadCornerCount(corners.len()));
        }
        let mut edges = self
            .0
            .iter()
            .filter(|(_, value)| value.len() == 3)
            .map(|(key, _)| key)
            .copied()
            .collect::<AHashSet<_>>();
        if edges.len() % 4 != 0 || edges.is_empty() {
            return Err(ObscuredAirfieldError::BadEdgeCount(edges.len()));
        }

        let mut grid = AHashMap::new();
        let first_corner = corners.iter().next().copied().unwrap();
        grid.insert((0, 0), first_corner);
        let mut corner_links = self.0.get(&first_corner).unwrap().iter();
        let edge_1 = corner_links.next().copied().unwrap();
        let edge_2 = corner_links.next().copied().unwrap();
        grid.insert((0, 1), edge_1);
        grid.insert((1, 0), edge_2);
        corners.remove(&first_corner);
        edges.remove(&edge_1);
        edges.remove(&edge_2);

        let mut delta_iter = DELTAS.iter().copied();
        let mut delta = delta_iter.next().unwrap();
        let (mut xcoord, mut ycoord) = (2, 0);
        let mut previous = edge_2;
        while (xcoord, ycoord) != (0, 1) {
            if let Some(&found) = self.0[&previous].iter().find(|id| edges.contains(id)) {
                grid.insert((xcoord, ycoord), found);
                edges.remove(&found);
                previous = found;
            } else if let Some(&found) = self.0[&previous].iter().find(|id| corners.contains(id)) {
                grid.insert((xcoord, ycoord), found);
                corners.remove(&found);
                previous = found;
                delta = delta_iter.next().unwrap();
            } else {
                return Err(ObscuredAirfieldError::BadlyConnectedEdgesAndCorners);
            }
            xcoord += delta.0;
            ycoord += delta.1;
        }

        if !corners.is_empty() || !edges.is_empty() {
            return Err(ObscuredAirfieldError::BadlyConnectedEdgesAndCorners);
        }

        let (grid_min_x, grid_min_y, grid_max_x, grid_max_y) =
            grid.iter()
                .fold((i64::MAX, i64::MAX, i64::MIN, i64::MIN), |accum, value| {
                    let ((x, y), _) = value;
                    let (x, y) = (*x, *y);
                    (accum.0.min(x), accum.1.min(y), accum.2.max(x), accum.3.max(y))
                });

        if grid_min_x != 0 || grid_min_y != 0 || grid_max_x != grid_max_y {
            return Err(ObscuredAirfieldError::NonSquare);
        }
        if grid_max_x % 2 == 1 {
            return Err(ObscuredAirfieldError::SizeNotOdd);
        }

        let mut others = self
            .0
            .iter()
            .filter(|(_, value)| value.len() == 4)
            .map(|(key, _)| key)
            .copied()
            .collect::<AHashSet<_>>();

        if (grid_max_x - grid_min_x - 1) * (grid_max_y - grid_min_y - 1)
            != i64::try_from(others.len()).map_err(ObscuredAirfieldError::IntegerTooLarge)?
        {
            return Err(ObscuredAirfieldError::TooFewInteriors);
        }

        for row in (grid_min_y + 1)..grid_max_y {
            for column in (grid_min_x + 1)..grid_max_x {
                let above = grid.get(&(column, row - 1)).unwrap();
                let mut candidates = self.0[above].iter().copied().filter(|nid| others.contains(nid));
                let this = candidates.next().ok_or(ObscuredAirfieldError::MissingInterior)?;
                if candidates.next().is_some() {
                    return Err(ObscuredAirfieldError::AmbiguousInterior);
                }
                grid.insert((column, row), this);
                others.remove(&this);
            }
        }

        Ok(Grid {
            nodes: grid,
            size: grid_max_x + 1,
        })
    }
}

impl From<Input> for Network {
    fn from(value: Input) -> Self {
        let mut network = Self::default();
        for InputLink { id, links } in value.0 {
            network.0.entry(id).or_default();

            for link in links {
                network.connect(id, link);
            }
        }

        network
    }
}

fn part1(grid: &Grid) -> Result<u64, ObscuredAirfieldError> {
    let middle = (grid.size - 1) / 2;

    let center_value = grid
        .nodes
        .get(&(middle, middle))
        .ok_or(ObscuredAirfieldError::MissingMiddle)?; // this error might not be possible.

    Ok(center_value.0)
}

fn part2(grid: &Grid, id_coords: &[(i64, i64); 3], target: NodeId) -> Result<(i64, i64), ObscuredAirfieldError> {
    const TRANSFORMATIONS: &[Matrix3<i64>; 8] = &[
        Matrix3::new(1, 0, 0, 0, 1, 0, 0, 0, 1),   // identity
        Matrix3::new(0, 1, 0, -1, 0, 0, 0, 0, 1),  // Rotate 90
        Matrix3::new(-1, 0, 0, 0, -1, 0, 0, 0, 1), // Rotate 180
        Matrix3::new(0, -1, 0, 1, 0, 0, 0, 0, 1),  // Rotate 270
        Matrix3::new(1, 0, 0, 0, -1, 0, 0, 0, 1),  // Reflect top/bottom
        Matrix3::new(-1, 0, 0, 0, 1, 0, 0, 0, 1),  // Reflect left/right
        Matrix3::new(0, 1, 0, 1, 0, 0, 0, 0, 1),   // Reflect across diagional
        Matrix3::new(0, -1, 0, -1, 0, 0, 0, 0, 1), // Reflect anti-diagonal
    ];

    // Get current locations of ID 1, 2, and 3 (loc_1_orig, loc_2_orig, loc_3_orig)
    // Input guarantees exactly one location for each ID 1 through 3.
    let locations = grid.nodes.iter().fold([None; 4], |mut accum, value| {
        let node_val = value.1.0;
        if (1..=3).contains(&value.1.0) {
            accum[usize::try_from(node_val).expect("IDs 1 through 3 should fit in usize") - 1] = Some(*value.0);
        }
        if value.1.0 == target.0 {
            accum[3] = Some(*value.0);
        }
        accum
    });

    let [Some(loc_1_orig), Some(loc_2_orig), Some(loc_3_orig), Some(orig_target)] = locations else {
        return Err(ObscuredAirfieldError::IdMissing);
    };

    // Calculate transformation matrix T that moves ID 1 to it's final location
    let translate_to_origin = Matrix3::new_translation(&na::Vector2::new(-loc_1_orig.0, -loc_1_orig.1));
    let translate_from_origin = Matrix3::new_translation(&na::Vector2::new(id_coords[0].0, id_coords[0].1));

    // figure out which transforms after T move ID 2 to (29,59) Note that the possible transformations are
    // reflection/rotation with the ID 1 as the center of the alteration (i.e. ID 1 should not move)

    let source_2 = na::Vector3::new(loc_2_orig.0, loc_2_orig.1, 1);
    let source_3 = na::Vector3::new(loc_3_orig.0, loc_3_orig.1, 1);

    let target_2 = na::Vector3::new(id_coords[1].0, id_coords[1].1, 1);
    let target_3 = na::Vector3::new(id_coords[2].0, id_coords[2].1, 1);

    let correct_transformation = TRANSFORMATIONS
        .iter()
        .map(|trans| translate_from_origin * trans * translate_to_origin)
        .find(|matrix| matrix * source_2 == target_2 && matrix * source_3 == target_3)
        .ok_or(ObscuredAirfieldError::NoTransformations)?;

    let result = correct_transformation * na::Vector3::new(orig_target.0, orig_target.1, 1);

    Ok((result.x, result.y))
}

fn main() -> Result<()> {
    let stdin = io::stdin();

    let mut input = String::new();
    stdin.lock().read_to_string(&mut input)?;
    let input = input.parse::<Input>()?;

    let start_time = std::time::Instant::now();
    input.validate()?;
    let network = Network::from(input.clone());
    let grid = network.form_grid()?;
    let part1 = part1(&grid)?;
    let part2 = part2(&grid, &[(47, 30), (29, 59), (56, 35)], NodeId(2026))?;
    let elapsed = start_time.elapsed();

    println!("Part1: {part1}");
    println!("Part2: {},{}", part2.0, part2.1);
    println!("Time: {elapsed:?}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    static SAMPLE: &str = indoc::indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test_case(&SAMPLE => vec![
        (1, vec![3,4,6]),
        (2, vec![5,9]),
        (3, vec![1,8]),
        (4, vec![1,9]),
        (5, vec![2,6,7]),
        (6, vec![1,5,8,9]),
        (7, vec![5,8]),
        (8, vec![3,6,7]),
        (9, vec![2,4,6]),
    ])]
    fn into_network(s: &str) -> Vec<(u64, Vec<u64>)> {
        let n = Network::from(s.parse::<Input>().unwrap());
        let mut result =
            n.0.iter()
                .map(|(a, b)| (a.0, b.iter().map(|n| n.0).collect::<Vec<_>>()))
                .collect::<Vec<_>>();
        for node in &mut result {
            node.1.sort_unstable();
        }
        result.sort();
        result
    }

    #[test]
    fn part1_sample() {
        let input = SAMPLE.parse::<Input>().unwrap();
        let network = Network::from(input);
        let grid = network.form_grid().unwrap();
        assert_eq!(part1(&grid), Ok(6));
    }

    #[test]
    fn part2_sample() {
        let input = SAMPLE.parse::<Input>().unwrap();
        let network = Network::from(input);
        let grid = network.form_grid().unwrap();
        assert_eq!(
            part2(&grid, &[(11, 20), (10, 22), (12, 20)], NodeId(7)).unwrap(),
            (12, 22)
        );
    }
}
