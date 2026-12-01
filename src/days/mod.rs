use crate::day::Day;

mod day1;

pub fn get() -> Vec<Box<dyn Day>> {
    vec![
        day1::day()
    ]
}