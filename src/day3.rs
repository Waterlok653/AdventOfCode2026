use std::collections::HashMap;
use std::fmt::Debug;
use std::fs;

pub fn part1() -> i32{
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day3.txt").expect("Error reading the file");
    let inputs = input.split("\n");
    let mut datas: Vec<DataDay3> = Vec::new();
    let mut hash_of_pos: HashMap<DataDay3, bool> = HashMap::new();

    let mut x = 0;
    for i in inputs{
        let mut y = 0;
        for j in i.chars() {
            if j == '#' {
                let obj = DataDay3 {
                    xPos: x,
                    yPos: y,
                };
                hash_of_pos.insert(obj, true);
                datas.push(obj);
            }
            y+=1;
        }
        x+=1;
    }
    let mut count = 0;
    for i in 0..datas.len() {
        for j in i+1..datas.len() {
            if (datas[i].xPos - datas[j].xPos).abs() ==  (datas[i].yPos - datas[j].yPos).abs() && datas.contains(&DataDay3 { xPos: datas[i].xPos, yPos: datas[j].yPos }) && datas.contains(&DataDay3 { xPos: datas[j].xPos, yPos: datas[i].yPos }) {
                count+=1;
            }
        }
    }
    return  count/2;

}
#[derive(Eq, Hash, PartialEq, Clone, Copy)]
struct DataDay3{
    xPos:i32,
    yPos:i32
}

pub fn part2() -> i32{
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day3.txt").expect("Error reading the file");
    let inputs = input.split("\n");
    let mut datas: Vec<DataDay3> = Vec::new();
    let mut hash_of_pos: HashMap<DataDay3, bool> = HashMap::new();

    let mut y = 0;
    for i in inputs{
        let mut x = 0;
        for j in i.chars() {
            if j == '#' {
                let obj = DataDay3 {
                    xPos: x,
                    yPos: y,
                };
                hash_of_pos.insert(obj, true);
                datas.push(obj);
            }
            x+=1;
        }
        y+=1;
    }
    let mut count = 0;
    for i in 0..datas.len() {
        for j in i+1..datas.len() {
            let move_on_x = (datas[j].xPos - datas[i].xPos);
            let move_on_y = (datas[j].yPos - datas[i].yPos);
            let third = DataDay3{
                xPos:datas[j].xPos-move_on_y,
                yPos:datas[j].yPos+move_on_x,
            };
            let forth = DataDay3{
                xPos:datas[i].xPos-move_on_y,
                yPos:datas[i].yPos+move_on_x,
            };
            if hash_of_pos.contains_key(&third) && hash_of_pos.contains_key(&forth) {
                count += 1;
            }
        }
    }
    return  count/2;

}