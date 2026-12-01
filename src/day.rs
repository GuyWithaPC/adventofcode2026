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

#[macro_export]
macro_rules! one_test {
    {} => {};
    {$f:ident($fi:expr) -> $fo:expr} => {
        paste::paste! {
            #[test]
            fn [<test_ $f>]() {
                let input: &str = $fi;
                let output: &str = stringify!($fo);
                match $f(input) {
                    Ok(res) => assert_eq!(res.to_string(), output),
                    Err(err) => panic!("Expected Ok, but got error: {:?}", err)
                }
            }
        }
    };
    {$f:ident($fi:expr) -> $fo:expr, $($rest:tt)*} => {
        paste::paste! {
            #[test]
            fn [<test_ $f>]() {
                let input: &str = $fi;
                let output: &str = stringify!($fo);
                match $f(input) {
                    Ok(res) => assert_eq!(res.to_string(), output),
                    Err(err) => panic!("Expected Ok, but got error: {:?}", err)
                }
            }
        }
        crate::one_test!{$($rest)*}
    };
}

#[macro_export]
macro_rules! tests {
    {$($input:tt)*} => {
        #[cfg(test)]
        mod tests {
            use super::*;
            crate::one_test!{$($input)*}
        }
    };
    // {$f:ident($fi:expr) -> $fo:expr} => {
    //     #[cfg(test)]
    //     mod tests {
    //         use super::*;
            
    //     }
    // };
    // {$p1i:expr => $p1o:expr, $p2i:expr => $p2o:expr} => {
    //     #[cfg(test)]
    //     mod tests {
    //         use super::*;
    //         const PART1_TEST_INPUT: &str = $p1i;
    //         const PART1_TEST_OUTPUT: &str = stringify!($p1o);
    //         const PART2_TEST_INPUT: &str = $p2i;
    //         const PART2_TEST_OUTPUT: &str = stringify!($p2o);
    //         #[test]
    //         fn test_part1() {
    //             match day().part1(PART1_TEST_INPUT) {
    //                 Ok(res) => assert_eq!(res, PART1_TEST_OUTPUT),
    //                 Err(err) => panic!("Expected Ok, but got error: {:?}", err)
    //             }
    //         }
    //         #[test]
    //         fn test_part2() {
    //             match day().part2(PART2_TEST_INPUT) {
    //                 Ok(res) => assert_eq!(res, PART2_TEST_OUTPUT),
    //                 Err(err) => panic!("Expected Ok, but got error: {:?}", err)
    //             }
    //         }
    //     }
    // };
}