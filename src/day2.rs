use std::fs;

pub fn part1() -> i32{
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day2.txt").expect("Error reading the file");
    let inputs = input.chars();
    let mut count = 0;
    let mut current = 'r';
    for x in inputs {
        loop {
            if x == current {
                current = next(current);
                count+=1;
                break;
            }
            current = next(current);
            count+=1;
        }
    }

    return count-1;

}
fn next(curent:char) -> char{
     match curent {
         'r' => return 'o',
         'o' => return 'y',
         'y' => return 'g',
         'g' => return 'b',
         'b' => return 'v',
         'v' => return 'r',
         _ => return 'r',
    };
}


pub fn part2() -> i32{
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day2.txt").expect("Error reading the file");
    let inputs = input.chars();
    let mut count = [0, 0, 0,0,0,0];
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
        real += count[index] * 6;
        count[index] = 0;
        let mut x = 6;
        while count[index] == 0 {
            index = (index + 5) % 6;
            x -= 1;
            if x == 0{
                break;
            }
            if(count[index] > 0){
                real += x;
                count[index] -= 1;
            }
        }
        if x == 0 {
            break;
        }
    }
    return real;
}
