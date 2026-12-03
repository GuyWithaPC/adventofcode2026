crate::day!(part1, part2);

fn part1(input: &str) -> usize {
    let mut counts: [u8; 1000] = [0; 1000];
    input.lines().for_each(|l| {
        let n = l.parse::<usize>().expect("failed to parse line");
        counts[n] += 1;
    });
    let (mut m1, mut m2, mut m3) = ((0, 0), (0, 0), (0, 0));
    for i in 0..1000 as usize {
        let count = counts[i];
        if count > m1.0 {
            if count > m2.0 {
                if count > m3.0 {
                    m1 = m2;
                    m2 = m3;
                    m3 = (count, i);
                } else {
                    m1 = m2;
                    m2 = (count, i);
                }
            } else {
                m1 = (count, i);
            }
        }
    }
    return m1.1 * m2.1 * m3.1;
}

fn part2(input: &str) -> usize {
    let mut counts: [u8; 1000] = [0; 1000];
    input.lines().for_each(|l| {
        let n = l.parse::<usize>().expect("failed to parse line");
        counts[n] += 1;
    });
    let (mut m1, mut m2, mut m3) = ((255, 0), (255, 0), (255, 0));
    for i in 0..1000 as usize {
        let count = counts[i];
        if count == 0 {
            continue;
        }
        if count < m1.0 {
            if count < m2.0 {
                if count < m3.0 {
                    m1 = m2;
                    m2 = m3;
                    m3 = (count, i);
                } else {
                    m1 = m2;
                    m2 = (count, i);
                }
            } else {
                m1 = (count, i);
            }
        }
    }
    return m1.1 * m2.1 * m3.1;
}

crate::tests! {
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
