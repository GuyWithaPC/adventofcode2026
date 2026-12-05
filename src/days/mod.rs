use crate::day::Day;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;

pub fn get() -> Vec<Box<dyn Day>> {
    vec![
        day1::day(),
        day2::day(),
        day3::day(),
        day4::day(),
        day5::day(),
    ]
}
