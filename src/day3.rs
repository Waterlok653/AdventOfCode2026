use std::cmp::{max, min};
use std::collections::{HashMap, HashSet};
use std::fs;

pub fn part1() -> i32{
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day3.txt").expect("Error reading the file");
    let inputs = input.split("\n");
    let mut datas: Vec<DataDay3> = Vec::new();
    let mut hash_of_pos: HashSet<DataDay3> = HashSet::new();

    let mut x = 0;
    for i in inputs{
        let mut y = 0;
        for j in i.chars() {
            if j == '#' {
                let obj = DataDay3 {
                    x_pos: x,
                    y_pos: y,
                };
                hash_of_pos.insert(obj);
                datas.push(obj);
            }
            y+=1;
        }
        x+=1;
    }
    let mut count = 0;
    for i in 0..datas.len() {
        for j in 1..=min(datas[i].x_pos, datas[i].y_pos) {
            let mut pos = DataDay3{
                x_pos:datas[i].x_pos,
                y_pos:datas[i].y_pos - j,
            };
            if hash_of_pos.contains(&pos) {
                pos.x_pos -= j;
                if hash_of_pos.contains(&pos) {
                    pos.y_pos += j;
                    if hash_of_pos.contains(&pos) {
                        count += 1;
                    }
                }
            }
        }
    }
    return  count;

}
#[derive(Eq, Hash, PartialEq, Clone, Copy)]
struct DataDay3{
    x_pos:i32,
    y_pos:i32
}

pub fn part2() -> i32{
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day3.txt").expect("Error reading the file");
    let inputs = input.split("\n");
    let mut datas: Vec<DataDay3> = Vec::new();
    let mut hash_of_pos: HashSet<DataDay3> = HashSet::new();

    let mut y = 0;
    for i in inputs{
        let mut x = 0;
        for j in i.chars() {
            if j == '#' {
                let obj = DataDay3 {
                    x_pos: x,
                    y_pos: y,
                };
                hash_of_pos.insert(obj);
                datas.push(obj);
            }
            x+=1;
        }
        y+=1;
    }
    let mut count = 0;
    for i in 0..datas.len() {
        for j in i+1..datas.len() {
            let move_on_x = (datas[j].x_pos - datas[i].x_pos);
            let move_on_y = (datas[j].y_pos - datas[i].y_pos);
            let third = DataDay3{
                x_pos:datas[j].x_pos -move_on_y,
                y_pos:datas[j].y_pos +move_on_x,
            };
            let forth = DataDay3{
                x_pos:datas[i].x_pos -move_on_y,
                y_pos:datas[i].y_pos +move_on_x,
            };
            if hash_of_pos.contains(&third) && hash_of_pos.contains(&forth) {
                count += 1;
            }
        }
    }
    return  count/2;

}