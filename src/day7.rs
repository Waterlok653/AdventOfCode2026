use std::cell::Cell;
use std::collections::HashMap;
use std::f32::NAN;
use std::fs;
use ascent::ascent;
use std::ops::Index;
use linrow::matrix::Matrix;
use linrow::def_matrix;
use linrow::operation_logger::NoopLogger;
use std::rc::Rc;
use ascent::aggregators::sum;
use ordered_float::OrderedFloat;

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


pub fn part2(){
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day7.txt").expect("Error reading the file").replace(",", " ");
    let inputs = input.split("\n");
    let mut prog = LogicProgram::default();
    for order in inputs {

        let mut part: Vec<String> = order.split(" ").map(|s| s.to_string()).collect();
        if part.len() == 5 {
            prog.at.push((part[0].to_string(), part[3].parse::<i32>().unwrap(), part[4].parse::<i32>().unwrap()));
        }
        else if !part[2].eq("between"){
            prog.from.push((part[0].to_string(), part[5].to_string(), part[2].parse::<i32>().unwrap(), part[3].parse::<i32>().unwrap()));
            prog.from.push((part[5].to_string(), part[0].to_string(), -(part[2].parse::<i32>().unwrap()), -(part[3].parse::<i32>().unwrap())));
        }
        else{
            prog.betwen.push((part[0].to_string(), part[3].to_string(), part[5].to_string()));
        }
    }

    while prog.position.iter().find(|x| {(*(*x)).0.eq("X")}).is_none() && prog.at.iter().find(|x| {(*(*x)).0.eq("X")}).is_none() {

        let mut hash_betwen :HashMap<String, i32> = HashMap::new();
        let mut hash_betwen_inverse :HashMap<i32, String> = HashMap::new();
        let mut matric:Vec<Vec<f64>> = Vec::new();
        for (center, front, back) in &prog.betwen {
            let mut indexc  = 0;
            let mut indexf  = 0;
            let mut indexb  = 0;
            if hash_betwen.contains_key(&center.to_string()) {
                indexc = *hash_betwen.get(&center.to_string()).unwrap();
            }
            else {
                indexc = hash_betwen.len() as i32;
                hash_betwen.insert(center.to_string(), indexc);
                hash_betwen_inverse.insert(indexc,center.to_string());

            }

            if hash_betwen.contains_key(&front.to_string()) {
                indexf = *hash_betwen.get(&front.to_string()).unwrap();
            }
            else {
                indexf = hash_betwen.len() as i32;
                hash_betwen.insert(front.to_string(), indexf);
                hash_betwen_inverse.insert(indexf,front.to_string());
            }

            if hash_betwen.contains_key(&back.to_string()) {
                indexb = *hash_betwen.get(&back.to_string()).unwrap();
            }
            else {
                indexb = hash_betwen.len() as i32;
                hash_betwen.insert(back.to_string(), indexb);
                hash_betwen_inverse.insert(indexb,back.to_string());
            }

            matric.push(Vec::new());

            for i in 0..hash_betwen.iter().count() {
                if (i as i32) == indexc {
                    matric.last_mut().unwrap().push(-2f64);
                }
                else if  (i as i32) == indexb{
                    matric.last_mut().unwrap().push(1f64);
                }
                else if  (i as i32) == indexf {
                    matric.last_mut().unwrap().push(1f64);
                }
                else {
                    matric.last_mut().unwrap().push(0f64);
                }
            }
        }
        for line in &mut matric {
            while line.len() < hash_betwen.len() {
                line.push(0f64);
            }
        }

        let num_rows = matric.len();
        let mut matrix = Matrix::new(matric).unwrap();
        matrix.reduced_row_echelon(&mut linrow::operation_logger::NoopLogger {});


        let mut did_add_info = true;
        while did_add_info {
            println!("{}", prog.at.len());
            did_add_info = false;
            for (name, column) in &hash_betwen {
                if prog.position.iter().find(|x| { (*(*x)).0.eq(name) }).is_none() && prog.at.iter().find(|x| { (*(*x)).0.eq(name) }).is_none() {
                    for i in 0..num_rows {
                        if matrix[i].row_elems[*column as usize] != 0f64
                        {
                            let mut sumx = 0f64;
                            let mut sumy = 0f64;
                            let mut is_correct = true;
                            for j in 0..matrix[i].row_elems.len() {
                                if j as i32 != *column && matrix[i].row_elems[j] != 0f64
                                {
                                    let mut position = prog.position.iter().find(|x| { (*(*x)).0.eq(hash_betwen_inverse.get(&(j as i32)).unwrap()) });
                                    if position.is_none() {
                                        position = prog.at.iter().find(|x| { (*(*x)).0.eq(hash_betwen_inverse.get(&(j as i32)).unwrap()) });
                                        if position.is_none() {
                                            is_correct = false;
                                            break;
                                        }
                                    }
                                    let (name_unwrap, x_un, y_un) = position.unwrap();
                                    sumx += ((*x_un as f64) * matrix[i].row_elems[j]);
                                    sumy += ((*y_un as f64) * matrix[i].row_elems[j]);
                                }
                            }
                            if !is_correct {
                                let xxx = name;
                                break;
                            }

                            let pivot = matrix[i].row_elems[*column as usize];
                            let final_x = ((-(sumx as f64)) / pivot).round();
                            let final_y = ((-(sumy as f64)) / pivot).round();
                            if final_x - final_x.round() != 0f64 || final_y - final_y.round() != 0f64 {
                                let gg = 0f64;
                            }
                            prog.at.push((name.to_string(), final_x as i32, final_y as i32));
                            did_add_info = true;
                        }
                    }
                }
            }
        }

        println!("Iteration {}: {} positions before", iteration, prog.position.len());
        prog.run();
        println!("Iteration {}: {} positions after", iteration, prog.position.len());
    }

    let (name, x, y) = prog.position.iter().find(|x| {(*(*x)).0.eq("X")}).unwrap();

    println!("Result : {},{}", x, y);

}

#[derive(PartialEq, Eq)]
enum TypeOfPosition {
    at,
    between,
    front,
    back,
    from
}

ascent! {
    struct LogicProgram;

    relation at(String, i32, i32);
    relation from(String, String, i32,i32);
    relation betwen(String, String, String);

    relation position(String, i32, i32);

    //if know it
    position(name, x, y) <-- at(name, x, y);


    //we can substitude
    position(name, x, y) <-- position(other, x, y), from(other, parent, dx, dy), from(name, parent, dx, dy);
    position(name, x, y) <-- position(other, x, y), betwen(name, front, back), betwen(other, front, back);
    position(name, x, y) <-- position(other, x, y), betwen(center, name, back), betwen(center, other, back);
    position(name, x, y) <-- position(other, x, y), betwen(center, front, name), betwen(center, front, other);

    //if it is from ont that i know
    position(name, x+dx, y+dy) <-- from(name, parent, dx, dy), position(parent, x, y);

    //if it is on a tripoint
    position(name, (x1 +x2) /2, (y1 +y2) /2) <-- betwen(name, front, back), position(front, x1, y1),  position(back, x2, y2);
    position(back, (x1 - (x2 - x1)), (y1 - (y2- y1))) <-- betwen(center, front, back), position(center, x1, y1),  position(front, x2, y2);
    position(front, (x2 + (x2 - x1)), (y2 + (y2- y1))) <-- betwen(center, front, back), position(back, x1, y1),  position(center, x2, y2);

    //if it is in the same tripoint than two that i know
    position(name, x, y) <-- position(other, x, y), betwen(other, front, back),  betwen(name, front, back);
    position(name, x, y) <-- position(other, x, y), betwen(center, other, back),  betwen(center, name, back);
    position(name, x, y) <-- position(other, x, y), betwen(center, front, other),  betwen(center, front, name);

    //if it know the deplacement on a trypoint
    position(front, x + dx / 2, y + dy / 2) <-- betwen(center, front, back), from(front, back, dx, dy), position(center, x, y);
    position(back, x - dx / 2, y - dy / 2) <-- betwen(center, front, back), from(front, back, dx, dy), position(center, x, y);


    from(center, center_other, dx, dy) <--  betwen(center, front, back), betwen(center_other, front_other, back_other), from(front, front_other, dx, dy), from(back, back_other, dx, dy);
    from(front, front_other, dx, dy) <--  betwen(center, front, back), betwen(center_other, front_other, back_other), from(center, center_other, dx, dy), from(back, back_other, dx, dy);
    from(back, back_other, dx, dy) <--  betwen(center, front, back), betwen(center_other, front_other, back_other), from(front, front_other, dx, dy), from(center, center_other, dx, dy);
}
