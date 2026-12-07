use std::cell::Cell;
use std::collections::HashMap;
use std::f32::NAN;
use std::fs;
use rslogic::state;
use rslogic::state::{Unif, State, PossibleStates};
use rslogic::goal;
use rslogic::goal::{Goal, fail, unify_val, unify_vars, conj, disj, pred};
use std::ops::Index;
use crate::day7::TypeOfPosition::at;

pub fn part1(){
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day7.txt").expect("Error reading the file").replace(",", " ");
    let inputs = input.split("\n");
    let mut list_of_order : HashMap<String, position> = HashMap::new();
    for order in inputs {
        let mut part: Vec<String> = order.split(" ").map(|s| s.to_string()).collect();
        if part.len() == 5 {
            list_of_order.insert(part[0].to_string(),position{x:part[3].parse().unwrap(), y:part[4].parse().unwrap(), type_of_position: TypeOfPosition::at, position1: "".to_string(), position2: "".to_string() });
        }
        else if !part[2].eq("between"){
            list_of_order.insert(part[0].to_string(),position{x:part[2].parse().unwrap(), y:part[3].parse().unwrap(), type_of_position: TypeOfPosition::from, position1: part[5].to_string(), position2: "".to_string() });
        }
        else{
            list_of_order.insert(part[0].to_string(),position{x:0, y:0, type_of_position: TypeOfPosition::between, position1: part[3].to_string(), position2: part[5].to_string() });
        }
    }

    let shovel = list_of_order.get("SHOVEL").unwrap();


    println!("Result : {},{}", shovel.get_x(&list_of_order), shovel.get_y(&list_of_order));
}

struct position {
    x:i32,
    y:i32,
    type_of_position: TypeOfPosition,
    position1: String,
    position2: String,
}

impl position {
    fn get_x(&self, hash_map: &HashMap<String, position>) -> i32{
        match self.type_of_position {
            TypeOfPosition::at => self.x,
            TypeOfPosition::from => self.x + hash_map.get(&self.position1).unwrap().get_x(hash_map),
            TypeOfPosition::between => (hash_map.get(&self.position1).unwrap().get_x(hash_map)+ hash_map.get(&self.position2).unwrap().get_x(hash_map))/2,
            _ => {0}
        }
    }
    fn get_y(&self, hash_map: &HashMap<String, position>) -> i32{
        match self.type_of_position {
            TypeOfPosition::at => self.y,
            TypeOfPosition::from => self.y + hash_map.get(&self.position1).unwrap().get_y(hash_map),
            TypeOfPosition::between => (hash_map.get(&self.position1).unwrap().get_y(hash_map)+ hash_map.get(&self.position2).unwrap().get_y(hash_map))/2,
            _ => {0}
        }

    }
}

struct PositionForTwo {
    name:String,
    has_been_seen_x:Cell<bool>,
    has_been_seen_y:Cell<bool>,
    final_x:Cell<f32>,
    final_y:Cell<f32>,
    position_link: Vec<PositionLink>,
}
struct PositionLink{
    from:String,
    x:i32,
    y:i32,
    type_of_position: TypeOfPosition,
    position1: String,
    position2: String,
}

impl PositionForTwo {
    fn get_x(&self, hash_map: &HashMap<String, PositionForTwo>) -> Result<i32, &str> {
        if self.has_been_seen_x.get()   {
            if self.final_x.get().is_nan() {
                return Err("");
            }
            else{
                return Ok(self.final_x.get() as i32);
            }
        }
        self.has_been_seen_x.set(true);

        for link in &self.position_link {
            if link.type_of_position.eq(&TypeOfPosition::at) {
                self.final_x.set(link.x as f32);
                break;
            }
            let pos1_of_link = hash_map.get(&link.position1);
            let x1 = pos1_of_link.unwrap().get_x(hash_map) ;

            if link.type_of_position.eq(&TypeOfPosition::from) {

                match x1 {
                    Ok(r) => self.final_x.set((r + link.x) as f32),
                    Err(r) => continue,
                }
                break;
            }

            let pos2_of_link = hash_map.get(&link.position2);

            let x2 = pos2_of_link.unwrap().get_x(hash_map) ;

            if link.type_of_position.eq(&TypeOfPosition::between) {
                match x1 {
                    Ok(r1) => match x2 {
                        Ok(r2) => self.final_x.set(((r1 + r2)/2) as f32),
                        Err(r) => continue,
                    },
                    Err(r) => continue,
                }
                break;
            }

            if link.type_of_position.eq(&TypeOfPosition::front) {
                match x1 {
                    Ok(r1) => match x2 {
                        Ok(r2) => self.final_x.set((r1 - (r2 -r1)) as f32),
                        Err(r) => continue,
                    },
                    Err(r) => continue,
                }
                break;
            }

            if link.type_of_position.eq(&TypeOfPosition::back) {
                match x1 {
                    Ok(r1) => match x2 {
                        Ok(r2) => self.final_x.set((r2 + (r2 - r1)) as f32),
                        Err(r) => continue,
                    },
                    Err(r) => continue,
                }
                break;
            }
        }

        Ok(self.final_x.get() as i32)
    }

    fn get_y(&self, hash_map: &HashMap<String, PositionForTwo>) -> Result<i32, &str> {
        if self.has_been_seen_y.get()   {
            if self.final_y.get().is_nan() {
                return Err("");
            }
            else{
                return Ok(self.final_y.get() as i32);
            }
        }
        self.has_been_seen_y.set(true);

        for link in &self.position_link {
            if link.type_of_position.eq(&TypeOfPosition::at) {
                self.final_y.set(link.y as f32);
                break;
            }
            let pos1_of_link = hash_map.get(&link.position1);
            let y1 = pos1_of_link.unwrap().get_y(hash_map) ;

            if link.type_of_position.eq(&TypeOfPosition::from) {

                match y1 {
                    Ok(r) => self.final_y.set((r + link.y) as f32),
                    Err(r) => continue,
                }
                break;
            }

            let pos2_of_link = hash_map.get(&link.position2);

            let y2 = pos2_of_link.unwrap().get_y(hash_map) ;

            if link.type_of_position.eq(&TypeOfPosition::between) {
                match y1 {
                    Ok(r1) => match y2 {
                        Ok(r2) => self.final_y.set(((r1 + r2)/2) as f32),
                        Err(r) => continue,
                    },
                    Err(r) => continue,
                }
                break;
            }

            if link.type_of_position.eq(&TypeOfPosition::front) {
                match y1 {
                    Ok(r1) => match y2 {
                        Ok(r2) => self.final_y.set((r1 - (r2 -r1)) as f32),
                        Err(r) => continue,
                    },
                    Err(r) => continue,
                }
                break;
            }

            if link.type_of_position.eq(&TypeOfPosition::back) {
                match y1 {
                    Ok(r1) => match y2 {
                        Ok(r2) => self.final_y.set((r2 + (r2 - r1)) as f32),
                        Err(r) => continue,
                    },
                    Err(r) => continue,
                }
                break;
            }
        }

        Ok(self.final_y.get() as i32)
    }
}



pub fn part2(){
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day7.txt").expect("Error reading the file").replace(",", " ");
    let inputs = input.split("\n");
    let mut list_of_order : HashMap<String, PositionForTwo> = HashMap::new();
    for order in inputs {
        let mut part: Vec<String> = order.split(" ").map(|s| s.to_string()).collect();

        if part.len() == 5 {
            if list_of_order.contains_key(&part[0].to_string()) {
                let mut current = list_of_order.remove(&part[0].to_string()).unwrap();
                current.position_link.push(PositionLink{
                    from: part[0].to_string(),
                    x:part[3].parse().unwrap(),
                    y:part[4].parse().unwrap(),
                    type_of_position: TypeOfPosition::at,
                    position1: "".to_string(),
                    position2: "".to_string(),
                });
                list_of_order.insert(part[0].to_string(), current);
            }
            else{
                list_of_order.insert(part[0].to_string(), PositionForTwo{
                    name: part[0].to_string(),
                    has_been_seen_x: Cell::new(false),
                    has_been_seen_y: Cell::new(false),
                    final_x: Cell::new(NAN),
                    final_y: Cell::new(NAN),
                    position_link: vec![PositionLink{
                        from: part[0].to_string(),
                        x:part[3].parse().unwrap(),
                        y:part[4].parse().unwrap(),
                        type_of_position: TypeOfPosition::at,
                        position1: "".to_string(),
                        position2: "".to_string(),
                    }],
                });
            }
        }
        else if part[4].eq("from"){
            if list_of_order.contains_key(&part[0].to_string()) {
                let mut current = list_of_order.remove(&part[0].to_string()).unwrap();
                current.position_link.push(PositionLink{
                    from: part[0].to_string(),
                    x:part[2].parse().unwrap(),
                    y:part[3].parse().unwrap(),
                    type_of_position: TypeOfPosition::from,
                    position1: part[5].to_string(),
                    position2: "".to_string(),
                });
                list_of_order.insert(part[0].to_string(), current);
            }
            else{
                list_of_order.insert(part[0].to_string(), PositionForTwo{
                    name: part[0].to_string(),
                    has_been_seen_x: Cell::new(false),
                    has_been_seen_y: Cell::new(false),
                    final_x: Cell::new(NAN),
                    final_y: Cell::new(NAN),
                    position_link: vec![PositionLink{
                        from: part[0].to_string(),
                        x:part[2].parse().unwrap(),
                        y:part[3].parse().unwrap(),
                        type_of_position: TypeOfPosition::from,
                        position1: part[5].to_string(),
                        position2: "".to_string(),
                    }],
                });
            }
            if list_of_order.contains_key(&format!("{}", part[5].to_string())) {
                let mut current = list_of_order.remove(&format!("{}", part[5].to_string())).unwrap();
                current.position_link.push(PositionLink{
                    from: part[5].to_string(),
                    x:-(part[2].parse::<i32>().unwrap()),
                    y:-(part[3].parse::<i32>().unwrap()),
                    type_of_position: TypeOfPosition::from,
                    position1: part[0].to_string(),
                    position2: "".to_string(),
                });
                list_of_order.insert(format!("{}", part[5].to_string()), current);
            }
            else{
                list_of_order.insert(format!("{}", part[5].to_string()), PositionForTwo{
                    name:format!("{}", part[5].to_string()),
                    has_been_seen_x: Cell::new(false),
                    has_been_seen_y: Cell::new(false),
                    final_x: Cell::new(NAN),
                    final_y: Cell::new(NAN),
                    position_link: vec![PositionLink{
                        from: part[5].to_string(),
                        x:-(part[2].parse::<i32>().unwrap()),
                        y:-(part[3].parse::<i32>().unwrap()),
                        type_of_position: TypeOfPosition::from,
                        position1: part[0].to_string(),
                        position2: "".to_string(),
                    }],
                });
            }
        }
        else{
            if list_of_order.contains_key(&part[0].to_string()) {
                let mut current = list_of_order.remove(&part[0].to_string()).unwrap();
                current.position_link.push(PositionLink{
                    from: part[0].to_string(),
                    x:0,
                    y:0,
                    type_of_position: TypeOfPosition::between,
                    position1: part[3].to_string(),
                    position2: part[5].to_string()
                });
                list_of_order.insert(part[0].to_string(), current);
            }
            else{
                list_of_order.insert(part[0].to_string(), PositionForTwo{
                    name: part[0].to_string(),
                    has_been_seen_x: Cell::new(false),
                    has_been_seen_y: Cell::new(false),
                    final_x: Cell::new(NAN),
                    final_y: Cell::new(NAN),
                    position_link: vec![PositionLink{
                        from: part[0].to_string(),
                        x:0,
                        y:0,
                        type_of_position: TypeOfPosition::between,
                        position1: part[3].to_string(),
                        position2: part[5].to_string()
                    }],
                });
            }

            if list_of_order.contains_key(&part[3].to_string()) {
                let mut current = list_of_order.remove(&part[3].to_string()).unwrap();
                current.position_link.push(PositionLink{
                    from: part[3].to_string(),
                    x:0,
                    y:0,
                    type_of_position: TypeOfPosition::front,
                    position1: part[0].to_string(),
                    position2: part[5].to_string()
                });
                list_of_order.insert(part[3].to_string(), current);
            }
            else{
                list_of_order.insert(part[3].to_string(), PositionForTwo{
                    name: part[3].to_string(),
                    has_been_seen_x: Cell::new(false),
                    has_been_seen_y: Cell::new(false),
                    final_x: Cell::new(NAN),
                    final_y: Cell::new(NAN),
                    position_link: vec![PositionLink{
                        from: part[3].to_string(),
                        x:0,
                        y:0,
                        type_of_position: TypeOfPosition::front,
                        position1: part[0].to_string(),
                        position2: part[5].to_string()
                    }],
                });
            }
            if list_of_order.contains_key(&part[5].to_string()) {
                let mut current = list_of_order.remove(&part[5].to_string()).unwrap();
                current.position_link.push(PositionLink{
                    from: part[5].to_string(),
                    x:0,
                    y:0,
                    type_of_position: TypeOfPosition::back,
                    position1: part[3].to_string(),
                    position2: part[0].to_string()
                });
                list_of_order.insert(part[5].to_string(), current);
            }
            else{
                list_of_order.insert(part[5].to_string(), PositionForTwo{
                    name: part[5].to_string(),
                    has_been_seen_x: Cell::new(false),
                    has_been_seen_y: Cell::new(false),
                    final_x: Cell::new(NAN),
                    final_y: Cell::new(NAN),
                    position_link: vec![PositionLink{
                        from: part[5].to_string(),
                        x:0,
                        y:0,
                        type_of_position: TypeOfPosition::back,
                        position1: part[3].to_string(),
                        position2: part[0].to_string()
                    }],
                });
            }
        }
    }
    let mut order_to_ad:Vec<PositionLink> = Vec::new();

    for order1 in &list_of_order {
        for order2 in &list_of_order {
            if order1.0.eq(order2.0) {
                continue;
            }
            for link1 in &order1.1.position_link {
                for link2 in &order2.1.position_link {
                    if link1.type_of_position.eq(&link2.type_of_position) {
                        match link1.type_of_position {
                            TypeOfPosition::at => {}
                            TypeOfPosition::from => {}
                            _ =>{
                                if link1.position1.eq(&link2.position1) &&  link1.position2.eq(&link2.position2) {
                                    order_to_ad.push(PositionLink{
                                        from: order1.1.name.clone(),
                                        x: 0,
                                        y: 0,
                                        type_of_position: TypeOfPosition::from,
                                        position1: order2.1.name.clone(),
                                        position2: "".to_string(),
                                    })
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    for x in order_to_ad {
        let mut tmp = list_of_order.remove(&x.from).unwrap();
        tmp.position_link.push(x);
        list_of_order.insert(tmp.name.clone(), tmp);
    }


    let x = list_of_order.get("X").unwrap();



    println!("Result : {},{}", x.get_x(&list_of_order).unwrap(), x.get_y(&list_of_order).unwrap());
}
#[derive(PartialEq, Eq)]
enum TypeOfPosition {
    at,
    between,
    front,
    back,
    from
}

