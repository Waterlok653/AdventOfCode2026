mod day1;
mod day10;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod day11;

use std::io::{self, Write};

fn main() {
    let mut day_to_do = 0;
    let mut part_of_day = 0;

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
        match day_to_do {
            1 => match part_of_day {
                1 => println!("Result : {}", day1::part1()),
                2 => println!("Result : {}", day1::part2()),
                _ => println!("Error"),
            },
            2 => match part_of_day {
                1 => println!("Result : {}", day2::part1()),
                2 => println!("Result : {}", day2::part2()),
                _ => println!("Error"),
            },
            3 => match part_of_day {
                1 => println!("Result : {}", day3::part1()),
                2 => println!("Result : {}", day3::part2()),
                _ => println!("Error"),
            },
            4 => match part_of_day {
                1 => println!("Result : {}", day4::part1()),
                2 => println!("Result : {}", day4::part2()),
                _ => println!("Error"),
            },
            5 => match part_of_day {
                1 => println!("Result : {}", day5::part1()),
                2 => println!("Result : {}", day5::part2()),
                _ => println!("Error"),
            },
            6 => match part_of_day {
                1 => println!("Result : {}", day6::part1()),
                2 => day6::part2(),
                _ => println!("Error"),
            },
            7 => match part_of_day {
                1 => day7::part1(),
                2 => day7::part2(),
                _ => println!("Error"),
            },
            8 => match part_of_day {
                1 => day8::part1(),
                2 => day8::part2(),
                _ => println!("Error"),
            },
            9 => match part_of_day {
                1 => println!("Result : {}", day9::part1()),
                2 => println!("Result : {}", day9::part2()),
                _ => println!("Error"),
            },
            10 => match part_of_day {
                1 => println!("Result : {}", day10::part1()),
                2 => println!("Result : {}", day10::part2()),
                _ => println!("Error"),
            },
            11 => match part_of_day {
                1 => println!("Result : {}", day11::part1()),
                2 => println!("Result : {}", day11::part2()),
                _ => println!("Error"),
            },
            _ => println!("Error"),
        }

}
