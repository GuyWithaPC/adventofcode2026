crate::day!(part1, part2);

fn parse_input(input: &str) -> Vec<Vec<usize>> {
    input
        .lines()
        .map(|l| {
            l.chars()
                .map(|c| match c {
                    '?' => 0,
                    'r' => 1,
                    'o' => 2,
                    'y' => 3,
                    'g' => 4,
                    'b' => 5,
                    'v' => 6,
                    uc => panic!("unexpected character {uc}"),
                })
                .collect()
        })
        .collect()
}

fn match_barcode(code: &[usize], seq: &[usize]) -> bool {
    let mut seq = seq.to_vec();
    let mut i = 0;
    for &c in code {
        if seq[i] == 0 {
            seq[i] = c;
        }
        if c != 0 && c != seq[i] {
            return false;
        }
        i = (i + 1) % seq.len();
    }
    return true;
}

fn min_barcode(code: &[usize]) -> usize {
    for i in 1..=code.len() {
        if match_barcode(code, &code[0..i]) {
            return i;
        }
    }
    unreachable!()
}

fn part1(input: &str) -> usize {
    let codes = parse_input(input);
    let mut total = 0;
    for code in codes {
        total += min_barcode(&code);
    }
    total
}

fn part2(input: &str) -> usize {
    let code: Vec<usize> = parse_input(input)
        .into_iter()
        .map(|v| v.into_iter())
        .flatten()
        .collect();
    min_barcode(&code)
}

crate::tests! {
    p1: "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???" => 16;
    p2: "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r" => 16;
}
