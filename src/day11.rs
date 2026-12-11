use std::collections::{HashSet, VecDeque};
use std::fs;

pub fn part1() -> i64 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day11.txt",
    )
    .expect("Error reading the file");
    let mut inputs = input.split("\n");

    let mut acc = 2026i64;

    for line in inputs {
        let mut order:Vec<String> = Vec::new();

        for x in line.split(" ") {
            order.push(x.to_string());
        }
        let mut can_do_it = true;
        if order.len() == 9 {
            if order[7].eq("<") {
                if !(acc < order[8].parse::<i64>().unwrap())  {
                    can_do_it = false;
                }
            }
            if order[7].eq(">") {
                if !(acc > order[8].parse::<i64>().unwrap())  {
                    can_do_it = false;
                }
            }
        }
        if can_do_it {
            if order[2].eq("acc") {
                acc = acc + order[4].parse::<i64>().unwrap()
            }

            if order[4].eq("acc") {
                acc = order[2].parse::<i64>().unwrap() - acc;
            }
        }
    }

    acc
}

pub fn part2() -> i64 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day11.txt",
    )
    .expect("Error reading the file");
    let mut inputs = input.rsplit("\n");

    let mut new_val:VecDeque<i64> = VecDeque::new();

    new_val.push_back(2026);
    let mut sum = 0;
    for line in inputs.into_iter() {
        let mut values:HashSet<i64> = HashSet::new();

        while !new_val.is_empty() {
            values.insert(new_val.pop_front().unwrap());
        }
        let mut order:Vec<String> = Vec::new();

        for x in line.split(" ") {
            order.push(x.to_string());
        }

        for x in values {
            let mut acc = x;
            let og = acc.clone();
            if order[2].eq("acc") {
                acc = (acc - order[4].parse::<i64>().unwrap())
            }

            if order[4].eq("acc") {
                acc = -(acc - order[2].parse::<i64>().unwrap());
            }
            if order.len() == 9 {
                if order[7].eq("<") {
                    if (acc < order[8].parse::<i64>().unwrap())  {
                        new_val.push_back(acc);
                    }
                    if !(og < order[8].parse::<i64>().unwrap()) {
                        new_val.push_back(og);
                    }
                }
                if order[7].eq(">") {
                    if (acc > order[8].parse::<i64>().unwrap())  {
                        new_val.push_back(acc);
                    }
                    if !(og > order[8].parse::<i64>().unwrap()) {
                        new_val.push_back(og);
                    }
                }
            }
            else{
                new_val.push_back(acc)
            }
        }
        sum = new_val.len();
    }


    sum as i64

}
