use std::collections::HashSet;

crate::day!(part1, part2);

#[derive(Debug, PartialEq, Clone, Copy)]
enum Op {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octalize,
    Backspace,
}

mod parse {
    use nom::{
        IResult, Parser,
        branch::alt,
        bytes::complete::tag,
        character::complete::{char, space1, usize},
        multi::separated_list0,
        sequence::{delimited, preceded, separated_pair},
    };

    use super::Op;

    fn button_inner(input: &str) -> IResult<&str, Op> {
        alt((
            tag("oct").map(|_| Op::Octalize),
            tag("bksp").map(|_| Op::Backspace),
            preceded(tag("*"), usize).map(|val| Op::Multiply(val)),
            preceded(tag("/"), usize).map(|val| Op::Divide(val)),
            separated_pair(usize, tag("->"), usize).map(|(a, b)| Op::Replace(a, b)),
            usize.map(|val| Op::Append(val)),
        ))
        .parse(input)
    }

    fn button(input: &str) -> IResult<&str, Op> {
        delimited(char('['), button_inner, char(']')).parse(input)
    }

    pub fn full(input: &str) -> IResult<&str, Vec<Op>> {
        separated_list0(space1, button).parse_complete(input)
    }
}

fn operate(val: usize, op: Op) -> usize {
    match op {
        Op::Append(n) => val * 10 + n,
        Op::Multiply(n) => val * n,
        Op::Divide(n) => val / n,
        Op::Replace(a, b) => val
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse::<usize>()
            .unwrap(),
        Op::Octalize => format!("{val:o}").parse::<usize>().unwrap(),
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
    reachable.insert(0);
    for _ in 0..3 {
        // honestly the worst iterator ever
        for n in reachable
            .iter()
            .copied()
            .collect::<Vec<usize>>()
            .into_iter()
        {
            for &op in ops.iter() {
                reachable.insert(operate(n, op));
            }
        }
    }
    reachable.into_iter().sum()
}

fn part2(input: &str) -> usize {
    let (_, ops) = parse::full(input).expect("input failed to parse");
    let mut reachable: HashSet<usize> = HashSet::new();
    reachable.insert(0);
    loop {
        let mut new = false;
        for n in reachable
            .iter()
            .copied()
            .collect::<Vec<usize>>()
            .into_iter()
        {
            for &op in ops.iter() {
                new |= reachable.insert(operate_constrained(n, op))
            }
        }
        if !new {
            break;
        }
    }
    reachable.into_iter().sum()
}

crate::tests! {
    p1: "[9] [*9] [/2] [1->9] [oct] [bksp]" => 4268;
    p2: "[9] [*9] [/2] [1->9] [oct] [bksp]" => 35332647;
}
