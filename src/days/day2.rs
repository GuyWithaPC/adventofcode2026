
crate::day!(part1);

fn parse_program(input: &str) -> Vec<usize> {
    input.chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        uc => panic!("unexpected character {uc} in program")
    }).collect()
}

fn distance_mod6(a: usize, b: usize) -> usize {
    if a < b {
        b - a
    } else {
        (6 - a) + b
    }
}

fn part1(input: &str) -> usize {
    let program = parse_program(input);
    let mut pos = 0;
    let mut distance = 0;
    for instruction in program {
        distance += distance_mod6(pos, instruction);
        pos = instruction;
    }
    distance
}

crate::tests!{
    p1: "obbvb" => 16
}