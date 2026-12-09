use std::fs;

pub fn part1() -> i32 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day2.txt",
    )
    .expect("Error reading the file");
    let inputs = input.chars();
    let mut count = 0;
    let mut current = 'r';
    for x in inputs {
        loop {
            //we are at the good position
            if x == current {
                current = next(current);
                //to move after if we have to same destination in a row
                count += 1;
                break;
            }
            current = next(current);
            count += 1;
        }
    }

    //to fix the of by one error
    count - 1
}

//to know the next object on band
fn next(current: char) -> char {
    match current {
        'r' => 'o',
        'o' => 'y',
        'y' => 'g',
        'g' => 'b',
        'b' => 'v',
        'v' => 'r',
        _ => 'r',
    }
}

pub fn part2() -> i32 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day2.txt",
    )
    .expect("Error reading the file");
    let inputs = input.chars();
    let mut count = [0, 0, 0, 0, 0, 0];

    //count every letter
    for x in inputs {
        match x {
            'r' => count[0] += 1,
            'o' => count[1] += 1,
            'y' => count[2] += 1,
            'g' => count[3] += 1,
            'b' => count[4] += 1,
            'v' => count[5] += 1,
            _ => count[0] += 0,
        };
    }
    let mut real = 0;
    let mut index = 0;
    loop {
        //add every letter of a type one time
        real += count[index] * 6;
        count[index] = 0;
        //the next jup is of 6
        let mut x = 6;
        while count[index] == 0 {
            //next letter we go from 2 to 1
            index = (index + 5) % 6;
            //the next letter is not of 6 but 5
            x -= 1;
            //if there is not a single next letter
            if x == 0 {
                break;
            }
            //we move to the next position
            if count[index] > 0 {
                real += x;
                count[index] -= 1;
            }
        }
        if x == 0 {
            break;
        }
    }
    real
}
