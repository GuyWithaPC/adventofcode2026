use std::collections::HashSet;

crate::day!(part1);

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

crate::tests! {
p1: "#.#.#
.....
#.#.#
.....
#.#.#" => 5
}
