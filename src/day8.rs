use std::fs;
use std::ops::Index;

pub fn part1() {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day8.txt",
    )
    .expect("Error reading the file");
    let mut inputs = input.split("\n");

    let mut password = inputs
        .nth(0)
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .to_string();
    let password_start: i32 = inputs
        .nth(0)
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse()
        .unwrap();
    let password_length: i32 = inputs
        .nth(0)
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse()
        .unwrap();

    let mut start = 0;
    loop {
        for i in (start..=(start * 2)).rev() {
            password.push(password.chars().nth(i).unwrap());
        }
        start += 1;

        if password.len() >= (password_length + password_start) as usize {
            break;
        }
    }
    print!("Result : ");
    for i in password_start - 1..password_start + password_length - 1 {
        print!("{}", password.chars().nth(i as usize).unwrap());
    }
    println!();
}

pub fn part2() {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day8.txt",
    )
    .expect("Error reading the file");
    let mut inputs = input.split("\n");

    let mut password = inputs
        .nth(0)
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .to_string();
    let password_start: i64 = inputs
        .nth(0)
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse::<i64>()
        .unwrap()
        + 100000000000000;
    let password_length: i64 = inputs
        .nth(0)
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse::<i64>()
        .unwrap();

    print!("Result : ");
    for i in password_start - 1..password_start + password_length - 1 {
        print!("{}", FindCharFor(i, password.to_string()));
    }
    println!();
}

fn FindCharFor(index: i64, root: String) -> char {
    if index < root.len() as i64 {
        return root.chars().nth(index as usize).unwrap();
    }
    let pos = index - root.len() as i64;
    let mut sum = 0;
    let mut step = 0;
    for i in 0..2147483647 {
        sum += i;
        if sum > pos {
            sum;
            step = i - 1;
            break;
        }
    }
    return FindCharFor(step + (sum - pos) - 1, root);
}
