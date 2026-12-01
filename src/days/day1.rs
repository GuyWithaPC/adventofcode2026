use std::collections::HashMap;

crate::day!(part1, part2);

fn part1(input: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    input.lines().for_each(|l| {
        let n = l.parse::<usize>().expect("failed to parse line");
        counts.entry(n).and_modify(|c| *c += 1).or_insert(1);
    });
    let mut sorted: Vec<(usize, usize)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    return sorted[0].0 * sorted[1].0 * sorted[2].0
}

fn part2(input: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    input.lines().for_each(|l| {
        let n = l.parse::<usize>().expect("failed to parse line");
        counts.entry(n).and_modify(|c| *c += 1).or_insert(1);
    });
    let mut sorted: Vec<(usize, usize)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, count)| count);
    return sorted[0].0 * sorted[1].0 * sorted[2].0
}

crate::tests!{
    p1: TEST_INPUT => 186276;
    p2: TEST_INPUT => 193050;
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