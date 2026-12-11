mod day1;
mod day10;
mod day11;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

use std::fs;
use std::io::{self, Write};
use std::time::Instant;

fn load_input(day: u32) -> String {
    let path = format!("{}/src/inputs/day{}.txt", env!("CARGO_MANIFEST_DIR"), day);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("Error reading {path}: {e}"))
}

fn run_part<T: std::fmt::Display>(
    day: u32,
    part: u32,
    input: &str,
    part1: fn(&str) -> T,
    part2: fn(&str) -> T,
) {
    let start = Instant::now();
    let result = match part {
        1 => part1(input),
        _ => part2(input),
    };
    let elapsed = start.elapsed();

    println!("Day {day} part {part} : {result}");
    println!("Time : {elapsed:?}");
}

fn main() {
    let mut day_to_do: u32 = 0;
    let mut part_of_day: u32 = 0;

    while day_to_do < 1 || day_to_do > 12 {
        print!("What day do you want to run [1..12]: ");
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        day_to_do = input.trim().parse().expect("Pleas enter a number");
    }

    while part_of_day < 1 || part_of_day > 2 {
        print!("What part of the day do you want to run [1 or 2]: ");
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        part_of_day = input.trim().parse().expect("Pleas enter a number");
    }

    let input = load_input(day_to_do);

    match day_to_do {
        1 => run_part(day_to_do, part_of_day, &input, day1::part1, day1::part2),
        2 => run_part(day_to_do, part_of_day, &input, day2::part1, day2::part2),
        3 => run_part(day_to_do, part_of_day, &input, day3::part1, day3::part2),
        4 => run_part(day_to_do, part_of_day, &input, day4::part1, day4::part2),
        5 => run_part(day_to_do, part_of_day, &input, day5::part1, day5::part2),
        6 => run_part(day_to_do, part_of_day, &input, day6::part1, day6::part2),
        7 => run_part(day_to_do, part_of_day, &input, day7::part1, day7::part2),
        8 => run_part(day_to_do, part_of_day, &input, day8::part1, day8::part2),
        9 => run_part(day_to_do, part_of_day, &input, day9::part1, day9::part2),
        10 => run_part(day_to_do, part_of_day, &input, day10::part1, day10::part2),
        11 => run_part(day_to_do, part_of_day, &input, day11::part1, day11::part2),
        _ => println!("Error"),
    }
}
