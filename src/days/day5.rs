use std::collections::HashSet;

crate::day!(part1, part2);

#[derive(Debug, PartialEq, Clone, Copy)]
enum Op<'a> {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(&'a str, &'a str),
    Octalize,
    Backspace,
}

mod parse {
    use nom::{
        IResult, Parser,
        branch::alt,
        bytes::complete::tag,
        character::complete::{char, digit1, space1, usize},
        multi::separated_list0,
        sequence::{delimited, preceded, separated_pair},
    };

    use super::Op;

    fn button_inner<'a>(input: &'a str) -> IResult<&'a str, Op<'a>> {
        alt((
            tag("oct").map(|_| Op::Octalize),
            tag("bksp").map(|_| Op::Backspace),
            preceded(tag("*"), usize).map(|val| Op::Multiply(val)),
            preceded(tag("/"), usize).map(|val| Op::Divide(val)),
            separated_pair(digit1, tag("->"), digit1).map(|(a, b)| Op::Replace(a, b)),
            usize.map(|val| Op::Append(val)),
        ))
        .parse(input)
    }

    fn button<'a>(input: &'a str) -> IResult<&'a str, Op<'a>> {
        delimited(char('['), button_inner, char(']')).parse(input)
    }

    pub fn full<'a>(input: &'a str) -> IResult<&'a str, Vec<Op<'a>>> {
        separated_list0(space1, button).parse_complete(input)
    }
}

fn operate(val: usize, op: Op) -> usize {
    match op {
        Op::Append(n) => val * 10 + n,
        Op::Multiply(n) => val * n,
        Op::Divide(n) => val / n,
        Op::Replace(a, b) => val.to_string().replace(a, b).parse().unwrap(),
        Op::Octalize => format!("{val:o}").parse().unwrap(),
        Op::Backspace => val / 10,
    }
}

fn operate_constrained(val: usize, op: Op) -> usize {
    let new = operate(val, op);
    if new > 9999 {
        return val;
    } else {
        return new;
    }
}

fn part1(input: &str) -> usize {
    let (_, ops) = parse::full(input).expect("input failed to parse");
    let mut reachable: HashSet<usize> = HashSet::new();
    let mut curr: Vec<usize> = Vec::new();
    curr.push(0);
    for _ in 0..3 {
        let mut next: Vec<usize> = Vec::new();
        for n in curr {
            for &op in ops.iter() {
                let newn = operate(n, op);
                if reachable.insert(newn) {
                    next.push(newn);
                }
            }
        }
        curr = next;
    }
    reachable.into_iter().sum()
}

fn part2(input: &str) -> usize {
    let (_, ops) = parse::full(input).expect("input failed to parse");
    let mut reachable: HashSet<usize> = HashSet::new();
    let mut new: Vec<usize> = Vec::new();
    new.push(0);
    while let Some(n) = new.pop() {
        for &op in ops.iter() {
            let newn = operate_constrained(n, op);
            if reachable.insert(newn) {
                new.push(newn)
            }
        }
    }
    reachable.into_iter().sum()
}

crate::tests! {
    p1: "[9] [*9] [/2] [1->9] [oct] [bksp]" => 4268;
    p2: "[9] [*9] [/2] [1->9] [oct] [bksp]" => 35332647;
}
