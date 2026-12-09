use std::collections::{HashMap, VecDeque};
use std::fs;

pub fn part1() -> i32 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day5.txt",
    )
    .expect("Error reading the file");
    let binding = input.replace("[", "").replace("]", "");
    let mut inputs = binding.split(" ");

    let mut possibility: HashMap<i32, i32> = HashMap::new();
    let mut next_op: VecDeque<Values> = VecDeque::new();

    next_op.push_back(Values { val: 0, level: 0 });
    while !next_op.is_empty() {
        let mut current = next_op.pop_front().unwrap();
        if possibility.contains_key(&current.val) {
            if possibility.get_key_value(&current.val).unwrap().1 >= &current.level {
                continue;
            } else {
                possibility.remove(&current.val);
            }
        }
        possibility.insert(current.val, current.level);

        if current.level == 3 {
            continue;
        }

        current.level += 1;
        let current_val = current.val;
        for x in inputs.clone() {
            current.val = current_val;
            if x.contains("*") {
                current.val *= x.replace("*", "").parse::<i32>().unwrap();
            } else if x.contains("/") {
                current.val /= x.replace("/", "").parse::<i32>().unwrap();
            } else if x.contains("->") {
                let mut a_and_b = x.split("->");
                let a = a_and_b.nth(0).unwrap();
                let b = a_and_b.nth(0).unwrap();
                current.val = current
                    .val
                    .to_string()
                    .replace(a, b)
                    .parse::<i32>()
                    .unwrap();
            } else if x.contains("oct") {
                current.val = from_dec_to_octal(current.val);
            } else if x.contains("bksp") {
                current.val /= 10;
            } else {
                current.val *= 10;
                current.val += x.parse::<i32>().unwrap();
            }
            next_op.push_back(current);
        }
    }
    let mut sum = 0;
    for x in possibility {
        println!("{}", x.0);
        sum += x.0;
    }
    sum
}
#[derive(Clone, Copy)]
struct Values {
    val: i32,
    level: i32,
}

fn from_dec_to_octal(mut val: i32) -> i32 {
    let mut result = 0;
    let mut i = 0;
    while val > 0 {
        result += val % 8 * (10_i32.pow(i));
        val /= 8;
        i += 1;
    }
    result
}

pub fn part2() -> i32 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day5.txt",
    )
    .expect("Error reading the file");
    let binding = input.replace("[", "").replace("]", "");
    let mut inputs = binding.split(" ");

    let mut possibility: HashMap<i32, i32> = HashMap::new();
    let mut next_op: VecDeque<Values> = VecDeque::new();

    next_op.push_back(Values { val: 0, level: 0 });
    while !next_op.is_empty() {
        let mut current = next_op.pop_front().unwrap();
        if current.val.to_string().len() > 4 {
            continue;
        }
        if possibility.contains_key(&current.val) {
            continue;
        }
        possibility.insert(current.val, current.level);

        current.level += 1;
        let current_val = current.val;
        for x in inputs.clone() {
            current.val = current_val;
            if x.contains("*") {
                current.val *= x.replace("*", "").parse::<i32>().unwrap();
            } else if x.contains("/") {
                current.val /= x.replace("/", "").parse::<i32>().unwrap();
            } else if x.contains("->") {
                let mut a_and_b = x.split("->");
                let a = a_and_b.nth(0).unwrap();
                let b = a_and_b.nth(0).unwrap();
                current.val = current
                    .val
                    .to_string()
                    .replace(a, b)
                    .parse::<i32>()
                    .unwrap();
            } else if x.contains("oct") {
                current.val = from_dec_to_octal(current.val);
            } else if x.contains("bksp") {
                current.val /= 10;
            } else {
                current.val *= 10;
                current.val += x.parse::<i32>().unwrap();
            }
            next_op.push_back(current);
        }
    }
    let mut sum = 0;
    for x in possibility {
        println!("{}", x.0);
        sum += x.0;
    }
    sum
}
