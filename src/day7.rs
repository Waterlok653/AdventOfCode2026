use std::collections::HashMap;
use std::fs;
use std::ops::Index;

pub fn part1(){
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day7.txt").expect("Error reading the file").replace(",", " ");
    let inputs = input.split("\n");
    let mut list_of_order : HashMap<String, position> = HashMap::new();
    for order in inputs {
        let mut part: Vec<String> = order.split(" ").map(|s| s.to_string()).collect();
        if part.len() == 5 {
            list_of_order.insert(part[0].to_string(),position{x:part[3].parse().unwrap(), y:part[4].parse().unwrap(), type_of_position:type_of_position::at, position1: "".to_string(), position2: "".to_string() });
        }
        else if !part[2].eq("between"){
            list_of_order.insert(part[0].to_string(),position{x:part[2].parse().unwrap(), y:part[3].parse().unwrap(), type_of_position:type_of_position::from, position1: part[5].to_string(), position2: "".to_string() });
        }
        else{
            list_of_order.insert(part[0].to_string(),position{x:0, y:0, type_of_position:type_of_position::between, position1: part[3].to_string(), position2: part[5].to_string() });
        }
    }

    let shovel = list_of_order.get("SHOVEL").unwrap();


    println!("Result : {},{}", shovel.get_x(&list_of_order), shovel.get_y(&list_of_order));
}

struct position {
    x:i32,
    y:i32,
    type_of_position: type_of_position,
    position1: String,
    position2: String,
}

impl position {
    fn get_x(&self, hash_map: &HashMap<String, position>) -> i32{
        match self.type_of_position {
            type_of_position::at => self.x,
            type_of_position::from => self.x + hash_map.get(&self.position1).unwrap().get_x(hash_map),
            type_of_position::between => (hash_map.get(&self.position1).unwrap().get_x(hash_map)+ hash_map.get(&self.position2).unwrap().get_x(hash_map))/2,
        }
    }
    fn get_y(&self, hash_map: &HashMap<String, position>) -> i32{
        match self.type_of_position {
            type_of_position::at => self.y,
            type_of_position::from => self.y + hash_map.get(&self.position1).unwrap().get_y(hash_map),
            type_of_position::between => (hash_map.get(&self.position1).unwrap().get_y(hash_map)+ hash_map.get(&self.position2).unwrap().get_y(hash_map))/2,
        }

    }
}
enum type_of_position {
    at,
    between,
    from
}

pub fn part2(){
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day7.txt").expect("Error reading the file").replace(",", " ");
    let inputs = input.split("\n");
    let mut list_of_order : HashMap<String, position> = HashMap::new();
    for order in inputs {
        let mut part: Vec<String> = order.split(" ").map(|s| s.to_string()).collect();
        if list_of_order.contains_key(&part[0].to_string()) {
            list_of_order.remove(&part[0].to_string());
        }
        if part.len() == 5 {
            list_of_order.insert(part[0].to_string(),position{x:part[3].parse().unwrap(), y:part[4].parse().unwrap(), type_of_position:type_of_position::at, position1: "".to_string(), position2: "".to_string() });
        }
        else if part[4].eq("from"){
            list_of_order.insert(part[0].to_string(),position{x:part[2].parse().unwrap(), y:part[3].parse().unwrap(), type_of_position:type_of_position::from, position1: part[5].to_string(), position2: "".to_string() });
            list_of_order.insert(part[5].to_string(),position{x:-(part[2].parse::<i32>().unwrap()), y:-(part[3].parse::<i32>().unwrap()), type_of_position:type_of_position::from, position1: part[0].to_string(), position2: "".to_string() });
        }
        else{
            list_of_order.insert(part[0].to_string(),position{x:0, y:0, type_of_position:type_of_position::between, position1: part[3].to_string(), position2: part[5].to_string() });
        }
    }

    let x = list_of_order.get("X").unwrap();


    println!("Result : {},{}", x.get_x(&list_of_order), x.get_y(&list_of_order));
}
