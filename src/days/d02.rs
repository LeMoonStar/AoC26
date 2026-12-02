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
    fn rearange_for_max_distance(&mut self) {
        let waypoint_counts = self.0.iter().fold(
            HashMap::new(),
            |mut acc: HashMap<Waypoint, usize>, current| {
                *acc.entry(*current).or_insert(0) += 1;
                acc
            },
        );

        self.0 = [
            Waypoint::Violet,
            Waypoint::Blue,
            Waypoint::Green,
            Waypoint::Yellow,
            Waypoint::Orange,
            Waypoint::Red,
        ]
        .into_iter()
        .flat_map(|waypoint| [waypoint].repeat(*waypoint_counts.get(&waypoint).unwrap_or(&0)))
        .collect()
    }

    fn get_distance_traveled(&self) -> usize {
        let mut waypoints = [
            Waypoint::Red,
            Waypoint::Orange,
            Waypoint::Yellow,
            Waypoint::Green,
            Waypoint::Blue,
            Waypoint::Violet,
        ]
        .into_iter()
        .cycle()
        .enumerate();

        self.0.iter().fold(0, |_, destination| {
            waypoints
                .find(|(_, waypoint)| waypoint == destination)
                .unwrap()
                .0
        })
    }
}

type Data = Program;
impl DayImpl<Data> for Day<CURRENT_DAY> {
    fn init_test() -> (Self, Data) {
        Self::init(include_str!("test_inputs/test02.txt"))
    }

    fn expected_results() -> (Answer, Answer) {
        (Answer::Number(17), Answer::Number(103))
    }

    fn init(input: &str) -> (Self, Data) {
        (Self {}, input.trim().into())
    }

    fn one(&self, data: &mut Data) -> Answer {
        Answer::Number(data.get_distance_traveled() as u64)
    }

    fn two(&self, data: &mut Data) -> Answer {
        data.rearange_for_max_distance();

        Answer::Number(data.get_distance_traveled() as u64)
    }
}
