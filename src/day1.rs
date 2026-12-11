use std::collections::HashMap;

pub fn part1(input: &str) -> i32 {
    let inputs = input.split("\n");

    //to store all the quantity of every object
    let mut quantity: HashMap<String, i32> = HashMap::new();

    for x in inputs {
        //it is already known
        if (quantity.contains_key(x)) {
            let number = quantity.get(x).unwrap();
            quantity.insert(x.parse().unwrap(), number + 1);
        } else {
            quantity.insert(x.parse().unwrap(), 1);
        }
    }

    //order by descending
    let mut result: Vec<_> = quantity.iter().collect();
    result.sort_by(|a, b| b.1.cmp(a.1));

    return result[0].0.parse::<i32>().unwrap()
        * result[1].0.parse::<i32>().unwrap()
        * result[2].0.parse::<i32>().unwrap();
}

pub fn part2(input: &str) -> i32 {
    let inputs = input.split("\n");

    //to store all the quantity of every object
    let mut quantity: HashMap<String, i32> = HashMap::new();

    for x in inputs {
        //it is already known
        if (quantity.contains_key(x)) {
            let number = quantity.get(x).unwrap();
            quantity.insert(x.parse().unwrap(), number + 1);
        } else {
            quantity.insert(x.parse().unwrap(), 1);
        }
    }

    //order by ascending
    let mut result: Vec<_> = quantity.iter().collect();
    result.sort_by(|a, b| a.1.cmp(b.1));

    return result[0].0.parse::<i32>().unwrap()
        * result[1].0.parse::<i32>().unwrap()
        * result[2].0.parse::<i32>().unwrap();
}
