use std::collections::HashMap;

use super::{Answer, Day, DayImpl};

const CURRENT_DAY: u8 = 2;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Copy, Hash)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn distance_to(self, destination: Self) -> usize {
        match (destination as usize + 6 - self as usize) % 6 {
            0 => 6,
            d => d,
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            c => panic!("Unexpected Waypoint type '{}' encountered", c),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Program(Vec<Waypoint>);

impl From<&str> for Program {
    fn from(value: &str) -> Self {
        Self(value.chars().map(|c| c.into()).collect())
    }
}

impl Program {
    fn rearrange_for_max_distance(&mut self) {
        let waypoint_counts = self.0.iter().fold(
            HashMap::new(),
            |mut acc: HashMap<Waypoint, usize>, current| {
                *acc.entry(*current).or_insert(0) += 1;
                acc
            },
        );

        self.0 = [
            Waypoint::Red,
            Waypoint::Violet,
            Waypoint::Blue,
            Waypoint::Green,
            Waypoint::Yellow,
            Waypoint::Orange,
        ]
        .into_iter()
        .flat_map(|waypoint| [waypoint].repeat(*waypoint_counts.get(&waypoint).unwrap_or(&0)))
        .collect()
    }

    fn get_distance_traveled(&self) -> usize {
        self.0
            .iter()
            .fold((Waypoint::Red, 0), |(current, distance), &destination| {
                (destination, distance + current.distance_to(destination))
            })
            .1
    }
}

type Data = Program;
impl DayImpl<Data> for Day<CURRENT_DAY> {
    fn init_test() -> (Self, Data) {
        Self::init(include_str!("test_inputs/test02.txt"))
    }

    fn expected_results() -> (Answer, Answer) {
        (Answer::Number(23), Answer::Number(103))
    }

    fn init(input: &str) -> (Self, Data) {
        (Self {}, input.trim().into())
    }

    fn one(&self, data: &mut Data) -> Answer {
        Answer::Number(data.get_distance_traveled() as u64)
    }

    fn two(&self, data: &mut Data) -> Answer {
        data.rearrange_for_max_distance();

        Answer::Number(data.get_distance_traveled() as u64)
    }
}
