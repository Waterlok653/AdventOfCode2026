use std::collections::HashMap;
use std::fs;

pub fn part1() -> i64 {
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day10.txt").expect("Error reading the file");
    let inputs = input.split("\n");

    let mut nodes:HashMap<(i64, i64), node> = HashMap::new();
    let mut shelter:Vec<(i64, i64)> = Vec::new();
    let mut robots:Vec<(i64, i64)> = Vec::new();
    let mut x = 0;
    let mut result  = 1;
    for line in inputs {
        if line.eq("") {
            let mut sum = 0;
            for i in 0..robots.len() {
                let mut robot = nodes.get(&robots[i]).unwrap().clone();
                sum += robot.get_step_from_end(&mut nodes);
            }

            result *= sum;
            nodes.clear();
            shelter.clear();
            robots.clear();
        }
        else{
            let mut y = 0;
            for ch in line.chars() {
                match ch {
                    'S' => {
                        shelter.push((x,y));
                        nodes.insert((x,y), node{
                            is_end: true,
                            is_visited: false,
                            know_value: false,
                            step_from_end: 0,
                            x:x,
                            y:y,
                        });
                    },
                    '@' => {
                        robots.push((x,y));
                        nodes.insert((x,y), node{
                            is_end: false,
                            is_visited: false,
                            know_value: false,
                            step_from_end: 0,
                            x:x,
                            y:y,
                        });
                    },
                    '.' => {
                        nodes.insert((x,y), node{
                            is_end: false,
                            is_visited: false,
                            know_value: false,
                            step_from_end: 0,
                            x:x,
                            y:y,
                        });
                    },
                    '#' => {  },
                    _ => {}
                }
                y+=1;
            }
            x+=1;
        }
    }

    result
}

pub fn part2() -> i64 {
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day10.txt").expect("Error reading the file");
    let inputs = input.split("\n");
    0
}
#[derive(Clone)]
struct node{
    is_end: bool,
    is_visited: bool,
    know_value: bool,
    step_from_end:i64,
    x:i64,
    y:i64
}
impl node {
    fn get_step_from_end(&mut self, nodes: &mut HashMap<(i64, i64), node>) -> i64{
        self.is_visited = true;
        if self.know_value {
            return self.step_from_end;
        }

        if self.is_end {
            self.step_from_end = 0;
        }
        else{
            let mut smallest = (nodes.len() + 1)as i64;
            let mut link:Vec<(i64,i64)> = Vec::new();

            if nodes.contains_key(&(self.x - 1, self.y)) {
                link.push((self.x - 1, self.y));
            }
            if nodes.contains_key(&(self.x + 1, self.y)) {
                link.push((self.x + 1, self.y));
            }
            if nodes.contains_key(&(self.x, self.y - 1)) {
                link.push((self.x, self.y - 1));
            }
            if nodes.contains_key(&(self.x, self.y + 1)) {
                link.push((self.x, self.y + 1));
            }

            for i in 0..link.len() {
                let mut current_val = nodes.get_mut(&mut link[i]).unwrap().clone();
                if current_val.is_visited && !current_val.know_value {
                    continue;
                }
                nodes.insert((self.x,self.y), self.clone());
                let current = current_val.get_step_from_end(nodes) + 1;
                if smallest > current {
                    smallest = current;
                }
            }
            self.step_from_end = smallest;
        }
        self.know_value = true;
        nodes.insert((self.x,self.y), self.clone());


        self.step_from_end
    }

}