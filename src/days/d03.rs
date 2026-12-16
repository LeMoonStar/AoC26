use std::collections::HashSet;

use super::{Answer, Day, DayImpl};

const CURRENT_DAY: u8 = 3;

#[derive(Debug, Clone)]
pub struct TreeMap {
    trees: HashSet<(usize, usize)>,
    dimensions: (usize, usize),
}

impl From<&str> for TreeMap {
    fn from(value: &str) -> Self {
        let trees: HashSet<(usize, usize)> = value
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars().enumerate().filter_map(move |(x, c)| match c {
                    '#' => Some((x, y)),
                    _ => None,
                })
            })
            .collect();

        let width = *trees.iter().map(|(x, _)| x).max().unwrap();
        let height = *trees.iter().map(|(_, y)| y).max().unwrap();

        Self {
            trees,
            dimensions: (height, width),
        }
    }
}

impl TreeMap {
    /// Count the number of squares with the given position as top left corner
    fn count_squares_at(&self, x: usize, y: usize) -> usize {
        if !self.trees.contains(&(x, y)) {
            return 0;
        }

        let max_length =
            (self.dimensions.1.saturating_sub(y)).min(self.dimensions.0.saturating_sub(x));

        let mut count = 0;

        for side_length in 1..=max_length {
            if self.trees.contains(&(x + side_length, y))
                && self.trees.contains(&(x, y + side_length))
                && self.trees.contains(&(x + side_length, y + side_length))
            {
                count += 1;
            }
        }

        count
    }

    fn count_squares(&self) -> usize {
        let mut count = 0;

        for tree in &self.trees {
            count += self.count_squares_at(tree.0, tree.1);
        }

        count
    }

    fn count_rotated_quares_top_of(&self, x: usize, y: usize) -> usize {
        // IDEA: Check vector to every other tree.
        // If the vector is x positive and y positive, take the vector, rotate by 90° and check if there is another tree at both trees + vector.
    }
}

type Data = TreeMap;
impl DayImpl<Data> for Day<CURRENT_DAY> {
    fn init_test() -> (Self, Data) {
        Self::init(include_str!("test_inputs/test03.txt"))
    }

    fn expected_results() -> (Answer, Answer) {
        (Answer::Number(5), Answer::Number(6))
    }

    fn init(input: &str) -> (Self, Data) {
        (Self {}, input.into())
    }

    fn one(&self, data: &mut Data) -> Answer {
        Answer::Number(data.count_squares() as u64)
    }

    fn two(&self, data: &mut Data) -> Answer {
        Answer::Number(0 as u64)
    }
}
