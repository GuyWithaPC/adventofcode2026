use anyhow::Context;

mod day;
mod days;

fn get_input(index: usize) -> anyhow::Result<String> {
    std::fs::read_to_string(&format!("inputs/day{}.txt", index + 1))
        .context(format!("Failed to read inputs/day{}.txt", index + 1))
}

fn main() -> anyhow::Result<()> {
    let args: Box<[String]> = std::env::args().collect();
    let day_n: isize;
    if args.len() == 2 {
        day_n = isize::from_str_radix(&args[1], 10).unwrap() - 1;
    } else {
        day_n = -1;
    }
    let solutions = days::get();
    if day_n == -1 {
        for i in 0..solutions.len() {
            println!("=== Day {} ===", i + 1);
            let input = get_input(i)?;
            print!("Part 1 -> ");
            match solutions[i].part1(&input) {
                Ok(v) => println!("{v}"),
                Err(e) => println!("Error: {e}"),
            }
            print!("Part 2 -> ");
            match solutions[i].part2(&input) {
                Ok(v) => println!("{v}"),
                Err(e) => println!("Error: {e}"),
            }
        }
    } else {
        let i: usize = day_n as usize;
        if i >= solutions.len() {
            return Err(anyhow::format_err!("Day {} is unimplemented", i + 1));
        }
        println!("=== Day {} ===", i + 1);
        let input = get_input(i)?;
        print!("Part 1 -> ");
        match solutions[i].part1(&input) {
            Ok(v) => println!("{v}"),
            Err(e) => println!("Error: {e}"),
        }
        print!("Part 2 -> ");
        match solutions[i].part2(&input) {
            Ok(v) => println!("{v}"),
            Err(e) => println!("Error: {e}"),
        }
    }
    Ok(())
}
