use std::{fmt::Display, panic::{RefUnwindSafe, UnwindSafe}};


pub trait Day {
    fn part1(&self, input: &str) -> anyhow::Result<String>;
    fn part2(&self, input: &str) -> anyhow::Result<String>;
}

pub struct DayImpl<T: Display + 'static, U: Display + 'static> {
    pub p1: &'static dyn Fn(&str) -> anyhow::Result<T>,
    pub p2: &'static dyn Fn(&str) -> anyhow::Result<U>,
}

impl <T, U> UnwindSafe for DayImpl<T, U>
where T: Display, U: Display {}
impl <T, U> RefUnwindSafe for DayImpl<T, U>
where T: Display, U: Display {}

impl <T, U> Day for DayImpl<T, U>
where T: Display, U: Display {
    fn part1(&self, input: &str) -> anyhow::Result<String> {
        (self.p1)(input).map(|v| format!("{v}"))
    }

    fn part2(&self, input: &str) -> anyhow::Result<String> {
        (self.p2)(input).map(|v| format!("{v}"))
    }
}

#[macro_export]
macro_rules! day {
    () => {
        use crate::day::{Day, DayImpl};
        fn unimp_day(_: &str) -> anyhow::Result<&'static str> {
            Ok("unimplemented")
        }
        pub fn day() -> Box<dyn Day> {
            Box::new(DayImpl {
                p1: &unimp_day,
                p2: &unimp_day
            })
        }
    };
    ($p1:ident) => {
        use crate::day::{Day, DayImpl};
        fn unimp_day(_: &str) -> anyhow::Result<&'static str> {
            Ok("unimplemented")
        }
        pub fn day() -> Box<dyn Day> {
            Box::new(DayImpl {
                p1: &$p1,
                p2: &unimp_day
            })
        }
    };
    ($p1:ident, $p2:ident) => {
        use crate::day::{Day, DayImpl};
        pub fn day() -> Box<dyn Day> {
            Box::new(DayImpl {
                p1: &$p1,
                p2: &$p2
            })
        }
    }
}