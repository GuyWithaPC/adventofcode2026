crate::day!(part1, part2);

fn parse_program(input: &str) -> Vec<usize> {
    input
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            uc => panic!("unexpected character {uc} in program"),
        })
        .collect()
}

fn distance_mod6(a: usize, b: usize) -> usize {
    if a < b { b - a } else { (6 - a) + b }
}

fn part1(input: &str) -> usize {
    let program = parse_program(input);
    distance(&program)
}

fn distance(program: &[usize]) -> usize {
    let mut pos = 0;
    let mut distance = 0;
    for instruction in program {
        distance += distance_mod6(pos, *instruction);
        pos = *instruction;
    }
    distance
}

fn part2(input: &str) -> usize {
    let program = parse_program(input);
    let sorted = program.into_iter().fold([0usize; 6], |mut m, n| {
        if n == 0 {
            m[0] += 1;
        } else {
            m[6 - n] += 1;
        }
        m
    });
    let mut distance = 0;
    let mut recent = 0;
    for i in 0..6 {
        if sorted[i] > 0 {
            let instruction = if i == 0 { 0 } else { 6 - i };
            distance += distance_mod6(recent, instruction) + 6 * (sorted[i] - 1);
            recent = instruction;
        }
    }
    distance
}

crate::tests! {
    p1: "obbvb" => 16;
    p2: "rybryb" => 32;
}
