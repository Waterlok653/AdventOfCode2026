use std::fs;

pub fn part1() -> i64{
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day9.txt").expect("Error reading the file");
    let inputs = input.split("\n");

    let mut board:Vec<Vec<char>> = Vec::new();

    for line in inputs {
        let mut new_line: Vec<char> = Vec::new();
        for cell in line.chars() {
            new_line.push(cell);
        }
        board.push(new_line);
    }
    let mut did_change = true;
    while did_change {
        did_change = false;
    for i in 0..board.len() {
        for j in 0..board[i].len() {
            if board[i][j] != '.' {
                continue;
            }
            let mut can_connect_top = true;
            let mut can_connect_bottom = true;
            let mut can_connect_right = true;
            let mut can_connect_left = true;
            let mut need_connect_top = false;
            let mut need_connect_bottom = false;
            let mut need_connect_right = false;
            let mut need_connect_left = false;

            if i == 0 {
                can_connect_top = false;
            }
            else {
                match board[i-1][j]  {
                    '#' => can_connect_top = false,
                    '-' => can_connect_top = false,
                    'L' => can_connect_top = false,
                    'J' => can_connect_top = false,
                    'F' => need_connect_top = true,
                    '7' => need_connect_top = true,
                    '|' => need_connect_top = true,
                    _ => {}
                }
            }
            if j == 0 {
                can_connect_left = false;
            }
            else {
                match board[i][j-1]  {
                    '#' => can_connect_left = false,
                    '|' => can_connect_left = false,
                    '7' => can_connect_left = false,
                    'J' => can_connect_left = false,
                    'F' => need_connect_left = true,
                    'L' => need_connect_left = true,
                    '-' => need_connect_left = true,
                    _ => {}
                }
            }
            if i == board.len() - 1 {
                can_connect_bottom = false;
            }
            else {
                match board[i+1][j]  {
                    '#' => can_connect_bottom = false,
                    '-' => can_connect_bottom = false,
                    'F' => can_connect_bottom = false,
                    '7' => can_connect_bottom = false,
                    'J' => need_connect_bottom = true,
                    'L' => need_connect_bottom = true,
                    '|' => need_connect_bottom = true,
                    _ => {}
                }
            }
            if j == board[i].len() -1 {
                can_connect_right = false;
            }
            else {
                match board[i][j+1]  {
                    '#' => can_connect_right = false,
                    '|' => can_connect_right = false,
                    'F' => can_connect_right = false,
                    'L' => can_connect_right = false,
                    '-' => need_connect_right = true,
                    '7' => need_connect_right = true,
                    'J' => need_connect_right = true,
                    _ => {}
                }
            }

            match (can_connect_top, can_connect_right, can_connect_bottom, can_connect_left) {
                (true, false, true, false) => {
                    board[i][j] = '|';
                    did_change = true;
                },
                (false, true, false, true) => {
                    board[i][j] = '-';
                    did_change = true;
                },
                (false, true, true, false) => {
                    board[i][j] = 'F';
                    did_change = true;
                },
                (false, false, true, true) => {
                    board[i][j] = '7';
                    did_change = true;
                },
                (true, true, false, false) => {
                    board[i][j] = 'L';
                    did_change = true;
                },
                (true, false, false, true) => {
                    board[i][j] = 'J';
                    did_change = true;
                },
                _ => {}
            }
            match (need_connect_top, need_connect_right, need_connect_bottom, need_connect_left) {
                (true, _, true, _) => {
                    board[i][j] = '|';
                    did_change = true;
                },
                (_, true, _, true) => {
                    board[i][j] = '-';
                    did_change = true;
                },
                (_, true, true, _) => {
                    board[i][j] = 'F';
                    did_change = true;
                },
                (_, _, true, true) => {
                    board[i][j] = '7';
                    did_change = true;
                },
                (true, true, _, _) => {
                    board[i][j] = 'L';
                    did_change = true;
                },
                (true, _, _, true) => {
                    board[i][j] = 'J';
                    did_change = true;
                },
                _ => {}
            }
        }
        }
    }
    let mut result = 0i64;

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            print!("{}", board[i][j]);
            result += (get_value_for_op(board[i][j]) * (1 + i  as i64 + (j as i64 * 1000i64)));
        }
        println!();
    }

    result
}

fn get_value_for_op(opp:char) -> i64{
    match opp {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}


pub fn part2() -> i64{
    let input = fs::read_to_string("/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day9.txt").expect("Error reading the file");
    let inputs = input.split("\n");

    let mut board:Vec<Vec<char>> = Vec::new();
    let mut sum_of_block = 0;
    for line in inputs {
        let mut new_line: Vec<char> = Vec::new();
        for cell in line.chars() {
            new_line.push(cell);
        }
        board.push(new_line);
    }
    let mut did_change = true;
    while did_change {
        did_change = false;
        for i in 0..board.len() {
            for j in 0..board[i].len() {
                if board[i][j] != '.' {
                    if board[i][j] == '#' {
                        sum_of_block += 1;
                    }
                    continue;
                }
                let mut can_connect_top = true;
                let mut can_connect_bottom = true;
                let mut can_connect_right = true;
                let mut can_connect_left = true;
                let mut need_connect_top = false;
                let mut need_connect_bottom = false;
                let mut need_connect_right = false;
                let mut need_connect_left = false;

                if i == 0 {
                    can_connect_top = false;
                }
                else {
                    match board[i-1][j]  {
                        '#' => can_connect_top = false,
                        '-' => can_connect_top = false,
                        'L' => can_connect_top = false,
                        'J' => can_connect_top = false,
                        'F' => need_connect_top = true,
                        '7' => need_connect_top = true,
                        '|' => need_connect_top = true,
                        _ => {}
                    }
                }
                if j == 0 {
                    can_connect_left = false;
                }
                else {
                    match board[i][j-1]  {
                        '#' => can_connect_left = false,
                        '|' => can_connect_left = false,
                        '7' => can_connect_left = false,
                        'J' => can_connect_left = false,
                        'F' => need_connect_left = true,
                        'L' => need_connect_left = true,
                        '-' => need_connect_left = true,
                        _ => {}
                    }
                }
                if i == board.len() - 1 {
                    can_connect_bottom = false;
                }
                else {
                    match board[i+1][j]  {
                        '#' => can_connect_bottom = false,
                        '-' => can_connect_bottom = false,
                        'F' => can_connect_bottom = false,
                        '7' => can_connect_bottom = false,
                        'J' => need_connect_bottom = true,
                        'L' => need_connect_bottom = true,
                        '|' => need_connect_bottom = true,
                        _ => {}
                    }
                }
                if j == board[i].len() -1 {
                    can_connect_right = false;
                }
                else {
                    match board[i][j+1]  {
                        '#' => can_connect_right = false,
                        '|' => can_connect_right = false,
                        'F' => can_connect_right = false,
                        'L' => can_connect_right = false,
                        '-' => need_connect_right = true,
                        '7' => need_connect_right = true,
                        'J' => need_connect_right = true,
                        _ => {}
                    }
                }

                match (can_connect_top, can_connect_right, can_connect_bottom, can_connect_left) {
                    (true, false, true, false) => {
                        board[i][j] = '|';
                        did_change = true;
                    },
                    (false, true, false, true) => {
                        board[i][j] = '-';
                        did_change = true;
                    },
                    (false, true, true, false) => {
                        board[i][j] = 'F';
                        did_change = true;
                    },
                    (false, false, true, true) => {
                        board[i][j] = '7';
                        did_change = true;
                    },
                    (true, true, false, false) => {
                        board[i][j] = 'L';
                        did_change = true;
                    },
                    (true, false, false, true) => {
                        board[i][j] = 'J';
                        did_change = true;
                    },
                    _ => {}
                }
                match (need_connect_top, need_connect_right, need_connect_bottom, need_connect_left) {
                    (true, _, true, _) => {
                        board[i][j] = '|';
                        did_change = true;
                    },
                    (_, true, _, true) => {
                        board[i][j] = '-';
                        did_change = true;
                    },
                    (_, true, true, _) => {
                        board[i][j] = 'F';
                        did_change = true;
                    },
                    (_, _, true, true) => {
                        board[i][j] = '7';
                        did_change = true;
                    },
                    (true, true, _, _) => {
                        board[i][j] = 'L';
                        did_change = true;
                    },
                    (true, _, _, true) => {
                        board[i][j] = 'J';
                        did_change = true;
                    },
                    _ => {}
                }
            }
        }
    }

    finde_pavement(sum_of_block, &mut board);

    let mut result = 0i64;

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            print!("{}", board[i][j]);
            result += (get_value_for_op(board[i][j]) * (1 + i  as i64 + (j as i64 * 1000i64)));
        }
        println!();
    }

    result
}

fn finde_pavement(count_of_block:i32, board:&mut Vec<Vec<char>>) -> bool {
    for i in 0..board.len() {
        for j in 0..board[i].len() {
            if board[i][j] != '.' {
                if i == board.len() -1 && j == board[i].len() -1 {
                    let mut x = 0;
                    let mut y = 0;
                    let mut x_from = 1;
                    let mut y_from = 0;
                    let mut sum_visited = 1;
                    while !(x == 1 && y == 0) {
                        match board[x][y]  {
                            '|' =>{
                                if x - 1 == x_from {
                                    x_from = x;
                                    y_from = y;
                                    x +=1;
                                }
                                else {
                                    x_from = x;
                                    y_from = y;
                                    x -=1;
                                }
                            },
                            'F' => {
                                if x + 1 == x_from {
                                    x_from = x;
                                    y_from = y;
                                    y +=1;
                                }
                                else {
                                    x_from = x;
                                    y_from = y;
                                    x +=1;
                                }
                            },
                            'L' => {
                                if x - 1 == x_from {
                                    x_from = x;
                                    y_from = y;
                                    y += 1;
                                }
                                else {
                                    x_from = x;
                                    y_from = y;
                                    x -=1;
                                }
                            },
                            '-' => {
                                if y - 1 == y_from {
                                    x_from = x;
                                    y_from = y;
                                    y += 1;
                                }
                                else {
                                    x_from = x;
                                    y_from = y;
                                    y -=1;
                                }
                            },
                            '7' => {
                                if x + 1 == x_from {
                                    x_from = x;
                                    y_from = y;
                                    x -=1;
                                }
                                else {
                                    x_from = x;
                                    y_from = y;
                                    y -=1;
                                }
                            },
                            'J' => {
                                if x - 1 == x_from {
                                    x_from = x;
                                    y_from = y;
                                    y -= 1;
                                }
                                else {
                                    x_from = x;
                                    y_from = y;
                                    x -=1;
                                }
                            },
                            _ => {}
                        }
                        sum_visited += 1;
                    }

                    return sum_visited +count_of_block == (board.len() * board[0].len()) as i32;

                }
                continue;
            }
            let mut can_connect_top = true;
            let mut can_connect_bottom = true;
            let mut can_connect_right = true;
            let mut can_connect_left = true;

            if i == 0 {
                can_connect_top = false;
            }
            else {
                match board[i-1][j]  {
                    '#' => can_connect_top = false,
                    '-' => can_connect_top = false,
                    'L' => can_connect_top = false,
                    'J' => can_connect_top = false,
                    _ => {}
                }
            }
            if j == 0 {
                can_connect_left = false;
            }
            else {
                match board[i][j-1]  {
                    '#' => can_connect_left = false,
                    '|' => can_connect_left = false,
                    '7' => can_connect_left = false,
                    'J' => can_connect_left = false,
                    _ => {}
                }
            }
            if i == board.len() - 1 {
                can_connect_bottom = false;
            }
            else {
                match board[i+1][j]  {
                    '#' => can_connect_bottom = false,
                    '-' => can_connect_bottom = false,
                    'F' => can_connect_bottom = false,
                    '7' => can_connect_bottom = false,
                    _ => {}
                }
            }
            if j == board[i].len() -1 {
                can_connect_right = false;
            }
            else {
                match board[i][j+1]  {
                    '#' => can_connect_right = false,
                    '|' => can_connect_right = false,
                    'F' => can_connect_right = false,
                    'L' => can_connect_right = false,
                    _ => {}
                }
            }
            if can_connect_top && can_connect_bottom  {
                board[i][j] = '|';
                if finde_pavement(count_of_block, board) {
                    return true;
                }
                board[i][j] = '.';

            }
            if can_connect_top && can_connect_left  {
                board[i][j] = 'J';
                if finde_pavement(count_of_block, board) {
                    return true;
                }
                board[i][j] = '.';

            }
            if can_connect_top && can_connect_right  {
                board[i][j] = 'L';
                if finde_pavement(count_of_block, board) {
                    return true;
                }
                board[i][j] = '.';

            }
            if can_connect_bottom && can_connect_left  {
                board[i][j] = '7';
                if finde_pavement(count_of_block, board) {
                    return true;
                }
                board[i][j] = '.';

            }
            if can_connect_bottom && can_connect_right  {
                board[i][j] = 'F';
                if finde_pavement(count_of_block, board) {
                    return true;
                }
                board[i][j] = '.';

            }
            if can_connect_right && can_connect_left  {
                board[i][j] = '-';
                if finde_pavement(count_of_block, board) {
                    return true;
                }
                board[i][j] = '.';
            }
        }
    }
    false
}