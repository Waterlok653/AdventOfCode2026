use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

pub fn part1(input: &str) -> i64 {
    let inputs = input.split("\n");

    let mut nodes: HashMap<(i64, i64), Node> = HashMap::new();
    let mut shelter: Vec<(i64, i64)> = Vec::new();
    let mut robots: Vec<(i64, i64)> = Vec::new();
    let mut x = 0;
    let mut result = 1;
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
        } else {
            let mut y = 0;
            for ch in line.chars() {
                match ch {
                    'S' => {
                        shelter.push((x, y));
                        nodes.insert(
                            (x, y),
                            Node {
                                is_end: true,
                                is_visited: false,
                                know_value: false,
                                step_from_end: 0,
                                x: x,
                                y: y,
                            },
                        );
                    }
                    '@' => {
                        robots.push((x, y));
                        nodes.insert(
                            (x, y),
                            Node {
                                is_end: false,
                                is_visited: false,
                                know_value: false,
                                step_from_end: 0,
                                x: x,
                                y: y,
                            },
                        );
                    }
                    '.' => {
                        nodes.insert(
                            (x, y),
                            Node {
                                is_end: false,
                                is_visited: false,
                                know_value: false,
                                step_from_end: 0,
                                x: x,
                                y: y,
                            },
                        );
                    }
                    '#' => {}
                    _ => {}
                }
                y += 1;
            }
            x += 1;
        }
    }

    result
}
fn move_robot(x: i32, y: i32, nodes: &mut HashMap<(i64, i64), Node>, order: i32) -> i64 {
    let mut new_x = x as i32;
    let mut new_y = y as i32;
    match order {
        0 => new_x -= 1,
        1 => new_y += 1,
        2 => new_x += 1,
        3 => new_y -= 1,
        _ => {}
    }
    if nodes.contains_key(&(new_x as i64, new_y as i64)) {
        return nodes
            .get(&(new_x as i64, new_y as i64))
            .unwrap()
            .clone()
            .get_step_from_end(nodes);
    }
    return nodes
        .get(&(x as i64, y as i64))
        .unwrap()
        .clone()
        .get_step_from_end(nodes);
}
#[derive(Hash, Eq, PartialEq, Clone)]
struct Multiverse {
    robots: Vec<(i64, i64)>,
    current_step: i32,
    current_sum:i32,
}
impl Ord for Multiverse {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.current_step+ other.current_sum / other.robots.len() as i32)
            .cmp(&(self.current_step + self.current_sum / self.robots.len() as i32 ))
    }
}
impl PartialOrd for Multiverse {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
pub fn part2(input: &str) -> i64 {
    let inputs = input.split("\n");

    let mut nodes: HashMap<(i64, i64), Node> = HashMap::new();
    let mut shelter: Vec<(i64, i64)> = Vec::new();
    let mut robots: Vec<(i64, i64)> = Vec::new();
    let mut x = 0;
    let mut result = 1;
    for line in inputs {
        if line.eq("") {
            let mut postion_visited: HashSet<Vec<(i64, i64)>> = HashSet::new();
            let mut current_position: BinaryHeap<Multiverse> = BinaryHeap::new();
            robots.sort_unstable();
            current_position.push(Multiverse {
                robots: robots.clone(),
                current_step: 0,
                current_sum:i32::MAX
            });
            let mut best = i32::MAX;
            'out: while !current_position.is_empty() {
                let mut current = current_position.pop().unwrap();
                if best < current.current_step || postion_visited.contains(&current.robots) {
                    continue;
                }
                let mut copy_of_pos: Vec<(i64, i64)> = Vec::new();

                for j in 0..current.robots.len() {
                    copy_of_pos.push(current.robots[j].clone())
                }
                copy_of_pos.sort_unstable();
                postion_visited.insert(copy_of_pos);

                current.current_step += 1;

                let current_robots = current.robots.clone();
                let old_sum = current.current_sum;
                for i in 0..4 {
                    let mut sum_diss = 0;
                    current.robots = current_robots.clone();
                    current.current_sum = old_sum;
                    for j in 0..current.robots.len() {
                        sum_diss += move_robot(
                            current.robots[j].0 as i32,
                            current.robots[j].1 as i32,
                            &mut nodes,
                            i,
                        );

                        if 0 == i {
                            current.robots[j].0 -= 1;
                            if !nodes.contains_key(&current.robots[j]) {
                                current.robots[j].0 += 1;
                            }
                        } else if 1 == i {
                            current.robots[j].1 += 1;
                            if !nodes.contains_key(&current.robots[j]) {
                                current.robots[j].1 -= 1;
                            }
                        } else if 2 == i {
                            current.robots[j].0 += 1;
                            if !nodes.contains_key(&current.robots[j]) {
                                current.robots[j].0 -= 1;
                            }
                        } else if 3 == i {
                            current.robots[j].1 -= 1;
                            if !nodes.contains_key(&current.robots[j]) {
                                current.robots[j].1 += 1;
                            }
                        }
                    }
                    current.robots.sort_unstable();

                    if sum_diss == 0 && best > current.current_step {
                        best = current.current_step;
                        current_position.clear();
                        break 'out;
                    }

                    current.current_sum = sum_diss as i32;
                    if !postion_visited.contains(&current.robots) {
                        current_position.push(current.clone());
                    }

                }
            }
            //x 24 27 69 500
            result *= best;
            nodes.clear();
            shelter.clear();
            robots.clear();
        } else {
            let mut y = 0;
            for ch in line.chars() {
                match ch {
                    'S' => {
                        shelter.push((x, y));
                        nodes.insert(
                            (x, y),
                            Node {
                                is_end: true,
                                is_visited: false,
                                know_value: false,
                                step_from_end: 0,
                                x: x,
                                y: y,
                            },
                        );
                    }
                    '@' => {
                        robots.push((x, y));
                        nodes.insert(
                            (x, y),
                            Node {
                                is_end: false,
                                is_visited: false,
                                know_value: false,
                                step_from_end: 0,
                                x: x,
                                y: y,
                            },
                        );
                    }
                    '.' => {
                        nodes.insert(
                            (x, y),
                            Node {
                                is_end: false,
                                is_visited: false,
                                know_value: false,
                                step_from_end: 0,
                                x: x,
                                y: y,
                            },
                        );
                    }
                    '#' => {}
                    _ => {}
                }
                y += 1;
            }
            x += 1;
        }
    }

    result as i64
}
#[derive(Clone)]
struct Node {
    is_end: bool,
    is_visited: bool,
    know_value: bool,
    step_from_end: i64,
    x: i64,
    y: i64,
}
impl Node {
    fn get_step_from_end(&mut self, nodes: &mut HashMap<(i64, i64), Node>) -> i64 {
        self.is_visited = true;
        if self.know_value {
            return self.step_from_end;
        }

        if self.is_end {
            self.step_from_end = 0;
        } else {
            let mut smallest = (nodes.len() + 1) as i64;
            let mut link: Vec<(i64, i64)> = Vec::new();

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
                nodes.insert((self.x, self.y), self.clone());
                let current = current_val.get_step_from_end(nodes) + 1;
                if smallest > current {
                    smallest = current;
                }
            }
            self.step_from_end = smallest;
        }
        if self.step_from_end >= (nodes.len() + 1) as i64 {
            self.know_value = false;
            self.is_visited = false;
        } else {
            self.know_value = true;
        }
        nodes.insert((self.x, self.y), self.clone());

        self.step_from_end
    }
}
