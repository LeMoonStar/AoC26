use super::{Answer, Day, DayImpl};

const CURRENT_DAY: u8 = 3;

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tile {
    #[default]
    Ground,
    Tree,
}

#[derive(Debug, Clone)]
pub struct TreeMap(Vec<Vec<Tile>>);

impl From<&str> for TreeMap {
    fn from(value: &str) -> Self {
        Self(
            value
                .lines()
                .map(|line| {
                    line.chars()
                        .map(move |c| match c {
                            '#' => Tile::Tree,
                            _ => Tile::Ground,
                        })
                        .collect()
                })
                .collect(),
        )
    }
}

impl TreeMap {
    /// Count the number of squares with the given position as top left corner
    fn count_squares_at(&self, x: usize, y: usize) -> usize {
        if *self.0.get(y).unwrap().get(x).unwrap() != Tile::Tree {
            return 0;
        }

        // There's definetly a better place to put this but I am tired and just wanna finish todays tasks.
        let height = self.0.len();
        let width = self.0.get(0).unwrap().len();

        let max_length = (height - y).min(width - x);

        let mut count = 0;

        for side_length in 1..max_length {
            if *self.0.get(y).unwrap().get(x + side_length).unwrap() == Tile::Tree
                && *self.0.get(y + side_length).unwrap().get(x).unwrap() == Tile::Tree
                && *self
                    .0
                    .get(y + side_length)
                    .unwrap()
                    .get(x + side_length)
                    .unwrap()
                    == Tile::Tree
            {
                count += 1;
            }
        }

        count
    }

    fn count_squares(&self) -> usize {
        let height = self.0.len();
        let width = self.0.get(0).unwrap().len();

        let mut count = 0;

        for y in 0..height {
            for x in 0..width {
                count += self.count_squares_at(x, y);
            }
        }

        count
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
