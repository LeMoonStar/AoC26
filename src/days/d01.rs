use std::collections::HashMap;

use super::{Answer, Day, DayImpl};

const CURRENT_DAY: u8 = 1;

type Data = Vec<usize>;
impl DayImpl<Data> for Day<CURRENT_DAY> {
    fn init_test() -> (Self, Data) {
        Self::init(include_str!("test_inputs/test01.txt"))
    }

    fn expected_results() -> (Answer, Answer) {
        (Answer::Number(186276), Answer::Number(193050))
    }

    fn init(input: &str) -> (Self, Data) {
        (
            Self {},
            input
                .lines()
                .map(|v| v.parse::<usize>().expect("error while parsing input."))
                .collect(),
        )
    }

    fn one(&self, data: &mut Data) -> Answer {
        let mut counts = data
            .into_iter()
            .fold(HashMap::new(), |mut acc, v| {
                acc.entry(*v).and_modify(|count| *count += 1).or_insert(1);
                acc
            })
            .into_iter()
            .collect::<Vec<_>>();

        counts.sort_by(|a, b| b.1.cmp(&a.1));

        let result = counts.get(0).unwrap().0 * counts.get(1).unwrap().0 * counts.get(2).unwrap().0;

        Answer::Number(result as u64)
    }

    fn two(&self, data: &mut Data) -> Answer {
        let mut counts = data
            .into_iter()
            .fold(HashMap::new(), |mut acc, v| {
                acc.entry(*v).and_modify(|count| *count += 1).or_insert(1);
                acc
            })
            .into_iter()
            .collect::<Vec<_>>();

        counts.sort_by(|a, b| a.1.cmp(&b.1));

        let result = counts.get(0).unwrap().0 * counts.get(1).unwrap().0 * counts.get(2).unwrap().0;

        Answer::Number(result as u64)
    }
}
