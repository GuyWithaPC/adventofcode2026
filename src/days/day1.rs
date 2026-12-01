use std::collections::HashMap;

use anyhow::{Context, Result};

crate::day!(part1, part2);

fn part1(input: &str) -> Result<usize> {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    input.lines().try_for_each(|l| {
        let n = l.parse::<usize>().context("failed to parse line")?;
        counts.entry(n).and_modify(|c| *c += 1).or_insert(1);
        Ok::<(), anyhow::Error>(())
    })?;
    let mut sorted: Vec<(usize, usize)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    return Ok(sorted[0].0 * sorted[1].0 * sorted[2].0)
}

fn part2(input: &str) -> Result<usize> {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    input.lines().try_for_each(|l| {
        let n = l.parse::<usize>().context("failed to parse line")?;
        counts.entry(n).and_modify(|c| *c += 1).or_insert(1);
        Ok::<(), anyhow::Error>(())
    })?;
    let mut sorted: Vec<(usize, usize)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, count)| count);
    return Ok(sorted[0].0 * sorted[1].0 * sorted[2].0)
}

crate::tests!{
    part1(TEST_INPUT) -> 186276,
    part2(TEST_INPUT) -> 193050
}

#[cfg(test)]
const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";