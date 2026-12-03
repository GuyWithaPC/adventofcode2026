use std::collections::HashSet;

crate::day!(part1, part2);

struct Grid {
    pub width: usize,
    pub points: HashSet<(usize, usize)>,
}

fn parse_input(input: &str) -> Grid {
    let width = input.chars().take_while(|c| *c != '\n').count();
    let mut points = HashSet::new();
    let mut row = 0;
    let mut col = 0;

    input.chars().for_each(|c| match c {
        '#' => {
            points.insert((row, col));
            col += 1;
        }
        '\n' => {
            col = 0;
            row += 1;
        }
        '.' => {
            col += 1;
        }
        uc => panic!("unexpected character {uc}"),
    });

    return Grid { width, points };
}

fn check_squares(grid: &Grid, row: usize, col: usize) -> usize {
    let mut squares = 0;
    for c in (col + 1)..grid.width {
        if grid.points.contains(&(row, c)) {
            let length = c - col;
            if grid.points.contains(&(row + length, col))
                && grid.points.contains(&(row + length, c))
            {
                squares += 1;
            }
        }
    }
    squares
}

fn part1(input: &str) -> usize {
    let grid = parse_input(input);
    let mut squares = 0;
    for (row, col) in grid.points.iter().copied() {
        squares += check_squares(&grid, row, col);
    }
    squares
}

fn part2(input: &str) -> usize {
    let grid = parse_input(input);
    let points: Vec<(usize, usize)> = grid.points.iter().copied().collect();
    let mut squares = 0;
    for (row_a, col_a) in points.iter().copied() {
        for (row_b, col_b) in grid.points.iter().copied() {
            if row_a >= row_b || col_a > col_b || (row_a == row_b && col_a == col_b) {
                continue
            }
            let (diff_r, diff_c) = (row_b - row_a, col_b - col_a);
            if col_a < diff_r || col_b < diff_r {
                continue
            }
            if grid.points.contains(&(row_a + diff_c, col_a - diff_r)) && grid.points.contains(&(row_b + diff_c, col_b - diff_r)) {
                squares += 1;
            }
        }
    }
    squares
}

crate::tests! {
p1: "#.#.#
.....
#.#.#
.....
#.#.#" => 5;
p2: "#.###
.##.#
##.##
.#.#.
.##.#" => 5;
}
