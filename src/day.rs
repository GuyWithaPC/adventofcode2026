use std::{any::Any, fmt::Display};


pub trait Day {
    fn part1(&self, input: &str) -> anyhow::Result<String>;
    fn part2(&self, input: &str) -> anyhow::Result<String>;
}

pub struct DayImpl<T: Display + 'static, U: Display + 'static> {
    pub p1: fn(&str) -> T,
    pub p2: fn(&str) -> U,
}

fn stringify_context(e: Box<dyn Any + Send + 'static>) -> String {
    let s: &str = if let Some(v) = e.downcast_ref::<&str>() {
        *v
    } else if let Some(v) = e.downcast_ref::<String>() {
        v.as_str()
    } else {
        "(unknown non-string payload)"
    };
    format!("{s}")
}

impl <T, U> Day for DayImpl<T, U>
where T: Display, U: Display {

    fn part1(&self, input: &str) -> anyhow::Result<String> {
        let prev_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let res = match std::panic::catch_unwind(|| {
            (self.p1)(input)
        }) {
            Ok(v) => Ok(v.to_string()),
            Err(e) => Err(anyhow::anyhow!(stringify_context(e)))
        };
        std::panic::set_hook(prev_hook);
        return res;
    }

    fn part2(&self, input: &str) -> anyhow::Result<String> {
        let prev_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let res = match std::panic::catch_unwind(|| {
            (self.p2)(input)
        }) {
            Ok(v) => Ok(v.to_string()),
            Err(e) => Err(anyhow::anyhow!(stringify_context(e)))
        };
        std::panic::set_hook(prev_hook);
        return res;
    }
}

#[macro_export]
macro_rules! day {
    () => {
        use crate::day::{Day, DayImpl};
        fn unimp_day(_: &str) -> &'static str {
            unimplemented!()
        }
        pub fn day() -> Box<dyn Day> {
            Box::new(DayImpl {
                p1: unimp_day,
                p2: unimp_day
            })
        }
    };
    ($p1:ident) => {
        use crate::day::{Day, DayImpl};
        fn unimp_day(_: &str) -> &'static str {
            unimplemented!()
        }
        pub fn day() -> Box<dyn Day> {
            Box::new(DayImpl {
                p1: $p1,
                p2: unimp_day
            })
        }
    };
    ($p1:ident, $p2:ident) => {
        use crate::day::{Day, DayImpl};
        pub fn day() -> Box<dyn Day> {
            Box::new(DayImpl {
                p1: $p1,
                p2: $p2
            })
        }
    }
}

#[macro_export]
macro_rules! one_test {
    {} => {};
    {$f:expr; ($fi:expr) -> $fo:expr} => {
        paste::paste! {
            #[test]
            fn [<test_ $f>]() {
                let input: &str = $fi;
                let output: &str = stringify!($fo);
                match ($f)(input) {
                    Ok(res) => assert_eq!(res.to_string(), output),
                    Err(err) => panic!("Expected Ok, but got error: {:?}", err)
                }
            }
        }
    };
    {$f:expr; ($fi:expr) -> $fo:expr, $($rest:tt)*} => {
        paste::paste! {
            #[test]
            fn [<test_ $f>]() {
                let input: &str = $fi;
                let output: &str = stringify!($fo);
                match ($f)(input) {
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
    {} => {};
    {p1 : $i1:expr => $o1:expr $(;)?} => {
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn test_p1() {
                let input: &str = $i1;
                let output: String = ($o1).to_string();
                match day().part1(input) {
                    Ok(res) => assert_eq!(res, output),
                    Err(err) => panic!("Expected Ok, but got error: {:?}", err)
                }
            }
        }
    };
    {p1 : $i1:expr => $o1:expr; p2 : $i2:expr => $o2:expr $(;)?} => {
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn test_p1() {
                let input: &str = $i1;
                let output: String = ($o1).to_string();
                match day().part1(input) {
                    Ok(res) => assert_eq!(res, output),
                    Err(err) => panic!("Expected Ok, but got error: {:?}", err)
                }
            }
            #[test]
            fn test_p2() {
                let input: &str = $i2;
                let output: String = ($o2).to_string();
                match day().part2(input) {
                    Ok(res) => assert_eq!(res, output),
                    Err(err) => panic!("Expected Ok, but got error: {:?}", err)
                }
            }
        }
    };
}