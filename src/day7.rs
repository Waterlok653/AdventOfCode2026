use linrow::matrix::Matrix;
use std::collections::HashMap;
use std::fs;

pub fn part1() {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day7.txt",
    )
    .expect("Error reading the file")
    .replace(",", " ");
    let inputs = input.split("\n");
    let mut list_of_order: HashMap<String, Position> = HashMap::new();
    for order in inputs {
        let part: Vec<String> = order.split(" ").map(|s| s.to_string()).collect();
        if part.len() == 5 {
            list_of_order.insert(
                part[0].to_string(),
                Position {
                    x: part[3].parse().unwrap(),
                    y: part[4].parse().unwrap(),
                    type_of_position: TypeOfPosition::At,
                    position1: "".to_string(),
                    position2: "".to_string(),
                },
            );
        } else if !part[2].eq("Between") {
            list_of_order.insert(
                part[0].to_string(),
                Position {
                    x: part[2].parse().unwrap(),
                    y: part[3].parse().unwrap(),
                    type_of_position: TypeOfPosition::From,
                    position1: part[5].to_string(),
                    position2: "".to_string(),
                },
            );
        } else {
            list_of_order.insert(
                part[0].to_string(),
                Position {
                    x: 0,
                    y: 0,
                    type_of_position: TypeOfPosition::Between,
                    position1: part[3].to_string(),
                    position2: part[5].to_string(),
                },
            );
        }
    }

    let shovel = list_of_order.get("SHOVEL").unwrap();

    println!(
        "Result : {},{}",
        shovel.get_x(&list_of_order),
        shovel.get_y(&list_of_order)
    );
}

struct Position {
    x: i32,
    y: i32,
    type_of_position: TypeOfPosition,
    position1: String,
    position2: String,
}

impl Position {
    fn get_x(&self, hash_map: &HashMap<String, Position>) -> i32 {
        match self.type_of_position {
            TypeOfPosition::At => self.x,
            TypeOfPosition::From => self.x + hash_map.get(&self.position1).unwrap().get_x(hash_map),
            TypeOfPosition::Between => {
                (hash_map.get(&self.position1).unwrap().get_x(hash_map)
                    + hash_map.get(&self.position2).unwrap().get_x(hash_map))
                    / 2
            }
        }
    }
    fn get_y(&self, hash_map: &HashMap<String, Position>) -> i32 {
        match self.type_of_position {
            TypeOfPosition::At => self.y,
            TypeOfPosition::From => self.y + hash_map.get(&self.position1).unwrap().get_y(hash_map),
            TypeOfPosition::Between => {
                (hash_map.get(&self.position1).unwrap().get_y(hash_map)
                    + hash_map.get(&self.position2).unwrap().get_y(hash_map))
                    / 2
            }
        }
    }
}

pub fn part2() {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day7.txt",
    )
    .expect("Error reading the file")
    .replace(",", " ");
    let inputs = input.lines();

    let mut list_of_order: Vec<(String, Position)> = Vec::new();
    for order in inputs {
        let part: Vec<String> = order.split(" ").map(|s| s.to_string()).collect();
        if part.len() == 5 {
            list_of_order.push((
                part[0].to_string(),
                Position {
                    x: part[3].parse().unwrap(),
                    y: part[4].parse().unwrap(),
                    type_of_position: TypeOfPosition::At,
                    position1: "".to_string(),
                    position2: "".to_string(),
                },
            ));
        } else if !part[2].eq("between") {
            list_of_order.push((
                part[0].to_string(),
                Position {
                    x: part[2].parse().unwrap(),
                    y: part[3].parse().unwrap(),
                    type_of_position: TypeOfPosition::From,
                    position1: part[5].to_string(),
                    position2: "".to_string(),
                },
            ));
        } else {
            list_of_order.push((
                part[0].to_string(),
                Position {
                    x: 0,
                    y: 0,
                    type_of_position: TypeOfPosition::Between,
                    position1: part[3].to_string(),
                    position2: part[5].to_string(),
                },
            ));
        }
    }

    let mut result_colum_x: Vec<f64> = Vec::new();
    let mut result_colum_y: Vec<f64> = Vec::new();
    let mut name_of_column: HashMap<String, i32> = HashMap::new();
    let mut name_of_column_inverse: HashMap<i32, String> = HashMap::new();

    let mut matric_x: Vec<Vec<f64>> = Vec::new();
    let mut matric_y: Vec<Vec<f64>> = Vec::new();
    for (name, link) in list_of_order {
        let mut index_current = 0;
        let mut index_p1 = 0;
        let mut index_p2 = 0;
        if name_of_column.contains_key(&name.to_string()) {
            index_current = *name_of_column.get(&name.to_string()).unwrap();
        } else {
            index_current = name_of_column.len() as i32;
            name_of_column.insert(name.to_string(), index_current);
            name_of_column_inverse.insert(index_current, name.to_string());
        }

        if link.position1 != "" {
            if name_of_column.contains_key(&link.position1.to_string()) {
                index_p1 = *name_of_column.get(&link.position1.to_string()).unwrap();
            } else {
                index_p1 = name_of_column.len() as i32;
                name_of_column.insert(link.position1.to_string(), index_p1);
                name_of_column_inverse.insert(index_p1, link.position1.to_string());
            }
        }

        if link.position2 != "" {
            if name_of_column.contains_key(&link.position2.to_string()) {
                index_p2 = *name_of_column.get(&link.position2.to_string()).unwrap();
            } else {
                index_p2 = name_of_column.len() as i32;
                name_of_column.insert(link.position2.to_string(), index_p2);
                name_of_column_inverse.insert(index_p2, link.position2.to_string());
            }
        }

        matric_x.push(Vec::new());
        matric_y.push(Vec::new());

        // Build the row: -2 for center, +1 for front and back, 0 elsewhere
        // This represents the equation: -2*center + front + back = 0
        for i in 0..name_of_column.iter().count() {
            match link.type_of_position {
                TypeOfPosition::At => {
                    if (i as i32) == index_current {
                        matric_x.last_mut().unwrap().push(1f64);
                        matric_y.last_mut().unwrap().push(1f64);
                    } else {
                        matric_x.last_mut().unwrap().push(0f64);
                        matric_y.last_mut().unwrap().push(0f64);
                    }

                    if i == 0 {
                        result_colum_x.push((link.x) as f64);
                        result_colum_y.push((link.y) as f64);
                    }
                }
                TypeOfPosition::Between => {
                    if (i as i32) == index_current {
                        matric_x.last_mut().unwrap().push(2f64);
                        matric_y.last_mut().unwrap().push(2f64);
                    } else if (i as i32) == index_p1 {
                        matric_x.last_mut().unwrap().push(-1f64);
                        matric_y.last_mut().unwrap().push(-1f64);
                    } else if (i as i32) == index_p2 {
                        matric_x.last_mut().unwrap().push(-1f64);
                        matric_y.last_mut().unwrap().push(-1f64);
                    } else {
                        matric_x.last_mut().unwrap().push(0f64);
                        matric_y.last_mut().unwrap().push(0f64);
                    }
                    if i == 0 {
                        result_colum_x.push((0) as f64);
                        result_colum_y.push((0) as f64);
                    }
                }
                TypeOfPosition::From => {
                    if (i as i32) == index_current {
                        matric_x.last_mut().unwrap().push(1f64);
                        matric_y.last_mut().unwrap().push(1f64);
                    } else if (i as i32) == index_p1 {
                        matric_x.last_mut().unwrap().push(-1f64);
                        matric_y.last_mut().unwrap().push(-1f64);
                    } else {
                        matric_x.last_mut().unwrap().push(0f64);
                        matric_y.last_mut().unwrap().push(0f64);
                    }

                    if i == 0 {
                        result_colum_x.push((link.x) as f64);
                        result_colum_y.push((link.y) as f64);
                    }
                }
            }
        }
    }

    let mut i = 0;
    for line in &mut matric_x {
        while line.len() < name_of_column.len() {
            line.push(0f64);
        }
        line.push(result_colum_x[i]);
        i += 1;
    }
    i = 0;
    for line in &mut matric_y {
        while line.len() < name_of_column.len() {
            line.push(0f64);
        }
        line.push(result_colum_y[i]);
        i += 1;
    }

    let num_rows = matric_x.len();
    // Apply Gaussian elimination to get reduced row echelon form
    let mut matrix_x = Matrix::new(matric_x).unwrap();
    matrix_x.reduced_row_echelon(&mut linrow::operation_logger::NoopLogger {});
    // Apply Gaussian elimination to get reduced row echelon form
    let mut matrix_y = Matrix::new(matric_y).unwrap();
    matrix_y.reduced_row_echelon(&mut linrow::operation_logger::NoopLogger {});

    let mut value_of_node_x: HashMap<i32, f64> = HashMap::new();
    let mut value_of_node_y: HashMap<i32, f64> = HashMap::new();

    let mut did_add_info = true;
    while did_add_info {
        println!("{}", value_of_node_x.len());
        did_add_info = false;
        // Try each unknown position (one per column in the matrix)
        for (_, column) in &name_of_column {
            // Skip if already known (in derived positions or absolute positions)
            if !value_of_node_x.contains_key(column) {
                for i in 0..num_rows {
                    // Found a row where this unknown has a non-zero coefficient
                    if matrix_x[i].row_elems[*column as usize] != 0f64 {
                        // Sum up contributions from other known variables in this row
                        let mut sumx = 0f64;
                        let mut is_correct = true;
                        for j in 0..matrix_x[i].row_elems.len() - 1 {
                            if j as i32 != *column && matrix_x[i].row_elems[j] != 0f64 {
                                // Look up the known position for column j
                                let mut position = value_of_node_x.get(&(j as i32));
                                if position.is_none() {
                                    is_correct = false;
                                    break;
                                }
                                let (x_un) = position.unwrap();
                                sumx = (((*x_un) * matrix_x[i].row_elems[j]) + sumx);
                            }
                        }
                        // If not all other variables in this row are known yet, try the next row
                        if !is_correct {
                            continue;
                        }

                        let pivot = matrix_x[i].row_elems[*column as usize];
                        let rhs = matrix_x[i].row_elems.last().unwrap();
                        let final_x = (rhs - sumx) / pivot;

                        value_of_node_x.insert(*column, final_x);
                        did_add_info = true;
                        break;
                    }
                }
            }
        }
    }

    did_add_info = true;
    while did_add_info {
        did_add_info = false;
        // Try each unknown position (one per column in the matrix)
        for (_, column) in &name_of_column {
            // Skip if already known (in derived positions or absolute positions)
            if !value_of_node_y.contains_key(column) {
                for i in 0..num_rows {
                    // Found a row where this unknown has a non-zero coefficient
                    if matrix_y[i].row_elems[*column as usize] != 0f64 {
                        // Sum up contributions from other known variables in this row
                        let mut sumy = 0f64;
                        let mut is_correct = true;
                        for j in 0..matrix_y[i].row_elems.len() - 1 {
                            if j as i32 != *column && matrix_y[i].row_elems[j] != 0f64 {
                                // Look up the known position for column j
                                let mut position = value_of_node_y.get(&(j as i32));
                                if position.is_none() {
                                    is_correct = false;
                                    break;
                                }
                                let (y_un) = position.unwrap();
                                sumy = (((*y_un) * matrix_y[i].row_elems[j]) + sumy);
                            }
                        }
                        // If not all other variables in this row are known yet, try the next row
                        if !is_correct {
                            continue;
                        }

                        let pivot = matrix_y[i].row_elems[*column as usize];
                        let rhs = matrix_y[i].row_elems.last().unwrap();
                        let final_y = (rhs - sumy) / pivot;

                        value_of_node_y.insert(*column, final_y);
                        did_add_info = true;
                        break;
                    }
                }
            }
        }
    }
    println!(
        "Result : {},{}",
        value_of_node_x
            .get(name_of_column.get("X").unwrap())
            .unwrap(),
        value_of_node_y
            .get(name_of_column.get("X").unwrap())
            .unwrap()
    );
}

#[derive(PartialEq, Eq)]
enum TypeOfPosition {
    At,
    Between,
    From,
}
