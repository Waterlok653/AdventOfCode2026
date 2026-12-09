use std::collections::{HashMap, HashSet};
use std::fs;

pub fn part1() -> i32 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day6.txt",
    )
    .expect("Error reading the file");
    let inputs = input.split("\n");
    let mut nodes: HashMap<i32, Node> = HashMap::new();

    for row in inputs {
        let tmp = row.replace("-", ",");
        let mut current = tmp.split(",");
        let current_light = current.nth(0).expect("REASON").parse::<i32>().unwrap();

        let mut existing_node = Node {
            value: current_light,
            nexts: Vec::new(),
        };
        if nodes.contains_key(&current_light) {
            existing_node = nodes.remove(&current_light).unwrap();
        }
        nodes.remove(&current_light);
        loop {
            let next_value = current.next();
            if next_value.is_none() {
                break;
            }
            let other_light = next_value.unwrap().parse::<i32>().unwrap();
            let mut other_node = Node {
                value: other_light,
                nexts: Vec::new(),
            };
            if nodes.contains_key(&other_light) {
                other_node = nodes.remove(&other_light).unwrap();
            }
            existing_node.nexts.push(other_light);
            other_node.nexts.push(existing_node.value);
            nodes.insert(other_light, other_node);
        }
        nodes.insert(current_light, existing_node);
    }
    let mut start = nodes.values().find(|&x| x.nexts.len() == 2).unwrap();
    let mut table = vec![vec![-1; nodes.len().isqrt()]; nodes.len().isqrt()];
    let mut already_visited: HashSet<i32> = HashSet::new();
    table[0][0] = start.value;
    already_visited.insert(start.value);
    for i in 0..table.len() {
        for j in 0..=i {
            if j >= table.len() || i - j >= table.len() {
                continue;
            }

            if j == 0 && i == j {
                continue;
            } else if i == j {
                table[i - j][j] = nodes
                    .values()
                    .find(|x| {
                        !already_visited.contains(&x.value)
                            && x.nexts.len() < 4
                            && x.nexts.contains(&table[i - j][j - 1])
                    })
                    .unwrap()
                    .value;
            } else if j == 0 {
                table[i - j][j] = nodes
                    .values()
                    .find(|x| {
                        !already_visited.contains(&x.value)
                            && x.nexts.len() < 4
                            && x.nexts.contains(&table[i - j - 1][j])
                    })
                    .unwrap()
                    .value;
            } else {
                table[i - j][j] = nodes
                    .values()
                    .find(|x| {
                        !already_visited.contains(&x.value)
                            && x.nexts.contains(&table[i - j][j - 1])
                            && x.nexts.contains(&table[i - j - 1][j])
                    })
                    .unwrap()
                    .value;
            }
            already_visited.insert(table[i - j][j]);
        }
    }
    println!();
    let x = table.len() / 2;
    table[x][x]
}
/*
[0-0][1-0][2-0]
[1-1][2-1][3-1]
[2-2][3-2][4-2]

4--9--2--1
|  |  |  |
1--6--5--1
|  |  |  |
3--8--7--1
|  |  |  |
3--8--7--1

 */

#[derive(Clone)]
struct Node {
    value: i32,
    nexts: Vec<i32>,
}
#[derive(Clone, Copy)]
struct Possition {
    x: i32,
    y: i32,
}

pub fn part2() {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day6.txt",
    )
    .expect("Error reading the file");
    let inputs = input.split("\n");
    let mut nodes: HashMap<i32, Node> = HashMap::new();

    for row in inputs {
        let tmp = row.replace("-", ",");
        let mut current = tmp.split(",");
        let current_light = current.nth(0).expect("REASON").parse::<i32>().unwrap();

        let mut existing_node = Node {
            value: current_light,
            nexts: Vec::new(),
        };
        if nodes.contains_key(&current_light) {
            existing_node = nodes.remove(&current_light).unwrap();
        }
        nodes.remove(&current_light);
        loop {
            let next_value = current.next();
            if next_value.is_none() {
                break;
            }
            let other_light = next_value.unwrap().parse::<i32>().unwrap();
            let mut other_node = Node {
                value: other_light,
                nexts: Vec::new(),
            };
            if nodes.contains_key(&other_light) {
                other_node = nodes.remove(&other_light).unwrap();
            }
            existing_node.nexts.push(other_light);
            other_node.nexts.push(existing_node.value);
            nodes.insert(other_light, other_node);
        }
        nodes.insert(current_light, existing_node);
    }
    let mut start = nodes.values().find(|&x| x.nexts.len() == 2).unwrap();
    let mut table = vec![vec![-1; nodes.len().isqrt()]; nodes.len().isqrt()];
    let mut already_visited: HashSet<i32> = HashSet::new();
    let mut pos: [Possition; 4] = [Possition { x: 0, y: 0 }; 4];
    table[0][0] = start.value;
    already_visited.insert(start.value);
    for i in 0..nodes.values().len() {
        for j in 0..=i {
            if j >= table.len() || i - j >= table.len() {
                continue;
            }

            if j == 0 && i == j {
                continue;
            } else if i == j {
                table[i - j][j] = nodes
                    .values()
                    .find(|x| {
                        !already_visited.contains(&x.value)
                            && x.nexts.len() < 4
                            && x.nexts.contains(&table[i - j][j - 1])
                    })
                    .unwrap()
                    .value;
            } else if j == 0 {
                table[i - j][j] = nodes
                    .values()
                    .find(|x| {
                        !already_visited.contains(&x.value)
                            && x.nexts.len() < 4
                            && x.nexts.contains(&table[i - j - 1][j])
                    })
                    .unwrap()
                    .value;
            } else {
                table[i - j][j] = nodes
                    .values()
                    .find(|x| {
                        !already_visited.contains(&x.value)
                            && x.nexts.contains(&table[i - j][j - 1])
                            && x.nexts.contains(&table[i - j - 1][j])
                    })
                    .unwrap()
                    .value;
            }
            if table[i - j][j] == 1 {
                pos[0] = Possition {
                    x: (i - j) as i32,
                    y: j as i32,
                };
            }
            if table[i - j][j] == 2 {
                pos[1] = Possition {
                    x: (i - j) as i32,
                    y: j as i32,
                };
            }
            if table[i - j][j] == 3 {
                pos[2] = Possition {
                    x: (i - j) as i32,
                    y: j as i32,
                };
            }
            if table[i - j][j] == 2026 {
                pos[3] = Possition {
                    x: (i - j) as i32,
                    y: j as i32,
                };
            }
            already_visited.insert(table[i - j][j]);
        }
    }
    let x_step1 = pos[0].x - pos[1].x; //should be 18
    let x_step2 = pos[0].x - pos[2].x; //should be -9
    let y_step2 = pos[0].y - pos[2].y; //should be -5

    let mut pos2: [Possition; 4] = [Possition { x: 0, y: 0 }; 4];

    let mut tmptable = vec![vec![-1; nodes.len().isqrt()]; nodes.len().isqrt()];
    for i in 0..tmptable.len() {
        for j in 0..tmptable.len() {
            let mut dest_i = i;
            if x_step2 >= 0 {
                dest_i = tmptable.len() - i - 1;
            }
            let mut dest_j = j;
            if y_step2 >= 0 {
                dest_j = tmptable.len() - j - 1;
            }

            if x_step1.abs() == 29 {
                let tmp = dest_i;
                dest_i = dest_j;
                dest_j = tmp;
            }

            tmptable[dest_i][dest_j] = table[i][j];

            if tmptable[dest_i][dest_j] == 1 {
                pos2[0] = Possition {
                    x: (dest_i) as i32,
                    y: dest_j as i32,
                };
            }
            if tmptable[dest_i][dest_j] == 2026 {
                pos2[3] = Possition {
                    x: (dest_i) as i32,
                    y: dest_j as i32,
                };
            }
        }
    }

    let x = 47 - pos2[0].x;
    let y = 30 - pos2[0].y;

    println!("Result : {},{}", x + pos[3].x, y + pos[3].y);
}
