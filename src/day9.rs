use std::fs;
use std::sync::Mutex;

static LIST_OF_CHANGE: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

pub fn part1() -> i64 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day9.txt",
    )
    .expect("Error reading the file");

    LIST_OF_CHANGE.lock().unwrap().clear();

    let inputs = input.split("\n");

    let mut board: Vec<Vec<char>> = Vec::new();

    for line in inputs {
        let mut new_line: Vec<char> = Vec::new();
        for cell in line.chars() {
            new_line.push(cell);
        }
        board.push(new_line);
    }

    find_value(&mut board);

    let mut result = 0i64;

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            result += (get_value_for_op(board[i][j]) * (1 + i as i64 + (j as i64 * 1000i64)));
        }
    }

    result
}

fn get_value_for_op(opp: char) -> i64 {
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

pub fn part2() -> i64 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day9.txt",
    )
    .expect("Error reading the file");
    let inputs = input.split("\n");

    LIST_OF_CHANGE.lock().unwrap().clear();

    let mut board: Vec<Vec<char>> = Vec::new();
    let mut sum_of_block = 0;
    for line in inputs {
        let mut new_line: Vec<char> = Vec::new();
        for cell in line.chars() {
            new_line.push(cell);
        }
        board.push(new_line);
    }

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            if board[i][j] == '#' {
                sum_of_block += 1;
            }
        }
    }
    find_value(&mut board);

    finde_pavement(sum_of_block, &mut board, 0, 0, 1, 0, 0);

    let mut result = 0i64;

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            print!("{}", board[i][j]);
            result += (get_value_for_op(board[i][j]) * (1 + i as i64 + (j as i64 * 1000i64)));
        }
        println!()
    }

    result
}

fn push_to_list_of_change(x: usize, y: usize) {
    LIST_OF_CHANGE.lock().unwrap().push((x, y));
}

fn find_value(board: &mut Vec<Vec<char>>) {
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
                } else {
                    match board[i - 1][j] {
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
                } else {
                    match board[i][j - 1] {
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
                } else {
                    match board[i + 1][j] {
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
                if j == board[i].len() - 1 {
                    can_connect_right = false;
                } else {
                    match board[i][j + 1] {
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

                match (
                    can_connect_top,
                    can_connect_right,
                    can_connect_bottom,
                    can_connect_left,
                ) {
                    (true, false, true, false) => {
                        board[i][j] = '|';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (false, true, false, true) => {
                        board[i][j] = '-';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (false, true, true, false) => {
                        board[i][j] = 'F';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (false, false, true, true) => {
                        board[i][j] = '7';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (true, true, false, false) => {
                        board[i][j] = 'L';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (true, false, false, true) => {
                        board[i][j] = 'J';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    _ => {}
                }
                match (
                    need_connect_top,
                    need_connect_right,
                    need_connect_bottom,
                    need_connect_left,
                ) {
                    (true, _, true, _) => {
                        board[i][j] = '|';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (_, true, _, true) => {
                        board[i][j] = '-';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (_, true, true, _) => {
                        board[i][j] = 'F';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (_, _, true, true) => {
                        board[i][j] = '7';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (true, true, _, _) => {
                        board[i][j] = 'L';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    (true, _, _, true) => {
                        board[i][j] = 'J';
                        push_to_list_of_change(i, j);
                        did_change = true;
                    }
                    _ => {}
                }
            }
        }
    }
}

fn finde_pavement(
    count_of_block: i32,
    board: &mut Vec<Vec<char>>,
    mut x: usize,
    mut y: usize,
    mut x_from: usize,
    mut y_from: usize,
    mut sum_visited: i32,
) -> bool {
    //let mut x_from = 1;
    let mut is_first_time = true;
    while !(x == 0 && y == 0) || is_first_time {
        is_first_time = false;
        match board[x][y] {
            '|' => {
                if x - 1 == x_from {
                    x_from = x;
                    y_from = y;
                    x += 1;
                } else {
                    x_from = x;
                    y_from = y;
                    x -= 1;
                }
            }
            'F' => {
                if x + 1 == x_from {
                    x_from = x;
                    y_from = y;
                    y += 1;
                } else {
                    x_from = x;
                    y_from = y;
                    x += 1;
                }
            }
            'L' => {
                if x - 1 == x_from {
                    x_from = x;
                    y_from = y;
                    y += 1;
                } else {
                    x_from = x;
                    y_from = y;
                    x -= 1;
                }
            }
            '-' => {
                if y - 1 == y_from {
                    x_from = x;
                    y_from = y;
                    y += 1;
                } else {
                    x_from = x;
                    y_from = y;
                    y -= 1;
                }
            }
            '7' => {
                if x + 1 == x_from {
                    x_from = x;
                    y_from = y;
                    y -= 1;
                } else {
                    x_from = x;
                    y_from = y;
                    x += 1;
                }
            }
            'J' => {
                if x - 1 == x_from {
                    x_from = x;
                    y_from = y;
                    y -= 1;
                } else {
                    x_from = x;
                    y_from = y;
                    x -= 1;
                }
            }
            '.' => break,
            _ => {}
        }

        sum_visited += 1;
    }

    if x == 0 && y == 0 {
        if sum_visited + count_of_block == (board.len() * board[0].len()) as i32 {
            return true;
        }
        return false;
    }

    let mut completed_board = board.clone();
    find_value(&mut completed_board);
    match containe_a_loop(&completed_board, count_of_block) {
        Loops::None => {}
        Loops::One => {
            for i in 0..board.len() {
                for j in 0..board[i].len() {
                    board[i][j] = completed_board[i][j];
                }
            }
            return true;
        }
        Loops::More => {
            LIST_OF_CHANGE.lock().unwrap().clear();
            return false;
        }
        Loops::Imposible => {
            LIST_OF_CHANGE.lock().unwrap().clear();
            return false;
        }
    }
    let mut initial = board.clone();
    for i in 0..board.len() {
        for j in 0..board[i].len() {
            board[i][j] = completed_board[i][j];
        }
    }

    if board[x][y] != '.' {
        if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
            return true;
        }

        for i in 0..board.len() {
            for j in 0..board[i].len() {
                board[i][j] = initial[i][j];
            }
        }
        return false;
    }

    let mut can_connect_top = true;
    let mut can_connect_bottom = true;
    let mut can_connect_right = true;
    let mut can_connect_left = true;
    let mut need_connect_top = false;
    let mut need_connect_bottom = false;
    let mut need_connect_right = false;
    let mut need_connect_left = false;

    if x == 0 {
        can_connect_top = false;
    } else {
        match board[x - 1][y] {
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
    if y == 0 {
        can_connect_left = false;
    } else {
        match board[x][y - 1] {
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
    if x == board.len() - 1 {
        can_connect_bottom = false;
    } else {
        match board[x + 1][y] {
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
    if y == board[x].len() - 1 {
        can_connect_right = false;
    } else {
        match board[x][y + 1] {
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
    let mut sum_of_need = 0;
    if need_connect_left {
        sum_of_need += 1;
    }
    if need_connect_top {
        sum_of_need += 1;
    }
    if need_connect_right {
        sum_of_need += 1;
    }
    if need_connect_bottom {
        sum_of_need += 1;
    }

    if sum_of_need > 2 {
        return false;
    }
    if sum_of_need == 2 {
        match (
            need_connect_top,
            need_connect_right,
            need_connect_bottom,
            need_connect_left,
        ) {
            (true, _, true, _) => {
                board[x][y] = '|';
                push_to_list_of_change(x, y);
            }
            (_, true, _, true) => {
                board[x][y] = '-';
                push_to_list_of_change(x, y);
            }
            (_, true, true, _) => {
                board[x][y] = 'F';
                push_to_list_of_change(x, y);
            }
            (_, _, true, true) => {
                board[x][y] = '7';
                push_to_list_of_change(x, y);
            }
            (true, true, _, _) => {
                board[x][y] = 'L';
                push_to_list_of_change(x, y);
            }
            (true, _, _, true) => {
                board[x][y] = 'J';
                push_to_list_of_change(x, y);
            }
            _ => {}
        }

        if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
            return true;
        }
        board[x][y] = '.';
        push_to_list_of_change(x, y);
    } else if sum_of_need == 1 {
        if need_connect_bottom {
            if can_connect_right {
                board[x][y] = 'F';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
            if can_connect_top {
                board[x][y] = '|';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
            if can_connect_left {
                board[x][y] = '7';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
        }
        if need_connect_top {
            if can_connect_right {
                board[x][y] = 'L';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
            if can_connect_left {
                board[x][y] = 'J';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
            if can_connect_bottom {
                board[x][y] = '|';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
        }
        if need_connect_right {
            if can_connect_top {
                board[x][y] = 'L';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
            if can_connect_left {
                board[x][y] = '-';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
            if can_connect_bottom {
                board[x][y] = 'F';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
        }
        if need_connect_left {
            if can_connect_right {
                board[x][y] = '-';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
            if can_connect_top {
                board[x][y] = 'J';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
            if can_connect_bottom {
                board[x][y] = '7';
                push_to_list_of_change(x, y);
                if finde_pavement(count_of_block, board, x, y, x_from, y_from, sum_visited) {
                    return true;
                }
                board[x][y] = '.';
                push_to_list_of_change(x, y);
            }
        }
    }

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            board[i][j] = initial[i][j];
        }
    }

    false
}

fn containe_a_loop(board: &Vec<Vec<char>>, count_of_block: i32) -> Loops {
            for k in 0..LIST_OF_CHANGE.lock().unwrap().len() {
            let &(i, j) = LIST_OF_CHANGE.lock().unwrap().get(k).unwrap();
            let mut top = '0';
            let mut left = '0';
            let mut bottom = '0';
            let mut right = '0';
            if i != 0 {
                top = board[i - 1][j];
            }
            if j != 0 {
                left = board[i][j - 1];
            }
            if i != board.len() - 1 {
                bottom = board[i + 1][j];
            }
            if j != board[i].len() - 1 {
                right = board[i][j + 1];
            }
            match board[i][j] {
                '#' => {
                    match top {
                        '#' => {}
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {}
                        '-' => {}
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match left {
                        '#' => {}
                        '|' => {}
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {}
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match right {
                        '#' => {}
                        '|' => {}
                        'F' => {}
                        'L' => {}
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {}
                        _ => {}
                    }

                    match bottom {
                        '#' => {}
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {}
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {}
                        '7' => {}
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {}
                        _ => {}
                    }
                }
                '|' => {
                    match top {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {}
                        'F' => {}
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {}
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match left {
                        '#' => {}
                        '|' => {}
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {}
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match right {
                        '#' => {}
                        '|' => {}
                        'F' => {}
                        'L' => {}
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {}
                        _ => {}
                    }

                    match bottom {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {}
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {}
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {}
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }
                }
                'F' => {
                    match top {
                        '#' => {}
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {}
                        '-' => {}
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match left {
                        '#' => {}
                        '|' => {}
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {}
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match right {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {}
                        '7' => {}
                        'J' => {}
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match bottom {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {}
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {}
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {}
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }
                }
                'L' => {
                    match top {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {}
                        'F' => {}
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {}
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match left {
                        '#' => {}
                        '|' => {}
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {}
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match right {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {}
                        '7' => {}
                        'J' => {}
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match bottom {
                        '#' => {}
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {}
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {}
                        '7' => {}
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {}
                        _ => {}
                    }
                }
                '-' => {
                    match top {
                        '#' => {}
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {}
                        '-' => {}
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match left {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {}
                        'L' => {}
                        '-' => {}
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match right {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {}
                        '7' => {}
                        'J' => {}
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match bottom {
                        '#' => {}
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {}
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {}
                        '7' => {}
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {}
                        _ => {}
                    }
                }
                '7' => {
                    match top {
                        '#' => {}
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {}
                        '-' => {}
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match left {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {}
                        'L' => {}
                        '-' => {}
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match right {
                        '#' => {}
                        '|' => {}
                        'F' => {}
                        'L' => {}
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {}
                        _ => {}
                    }

                    match bottom {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {}
                        'F' => {
                            return Loops::Imposible;
                        }
                        'L' => {}
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {}
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }
                }
                'J' => {
                    match top {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {}
                        'F' => {}
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {}
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match left {
                        '#' => {
                            return Loops::Imposible;
                        }
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {}
                        'L' => {}
                        '-' => {}
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {
                            return Loops::Imposible;
                        }
                        _ => {}
                    }

                    match right {
                        '#' => {}
                        '|' => {}
                        'F' => {}
                        'L' => {}
                        '-' => {
                            return Loops::Imposible;
                        }
                        '7' => {
                            return Loops::Imposible;
                        }
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {}
                        _ => {}
                    }

                    match bottom {
                        '#' => {}
                        '|' => {
                            return Loops::Imposible;
                        }
                        'F' => {}
                        'L' => {
                            return Loops::Imposible;
                        }
                        '-' => {}
                        '7' => {}
                        'J' => {
                            return Loops::Imposible;
                        }
                        '0' => {}
                        _ => {}
                    }
                }
                '.' => {
                    let mut sum_of_link = 0;
                    match top {
                        '#' => {}
                        '|' => {
                            sum_of_link += 1;
                        }
                        'F' => {
                            sum_of_link += 1;
                        }
                        'L' => {}
                        '-' => {}
                        '7' => {
                            sum_of_link += 1;
                        }
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match left {
                        '#' => {}
                        '|' => {}
                        'F' => {
                            sum_of_link += 1;
                        }
                        'L' => {
                            sum_of_link += 1;
                        }
                        '-' => {
                            sum_of_link += 1;
                        }
                        '7' => {}
                        'J' => {}
                        '0' => {}
                        _ => {}
                    }

                    match right {
                        '#' => {}
                        '|' => {}
                        'F' => {}
                        'L' => {}
                        '-' => {
                            sum_of_link += 1;
                        }
                        '7' => {
                            sum_of_link += 1;
                        }
                        'J' => {
                            sum_of_link += 1;
                        }
                        '0' => {}
                        _ => {}
                    }

                    match bottom {
                        '#' => {}
                        '|' => {
                            sum_of_link += 1;
                        }
                        'F' => {}
                        'L' => {
                            sum_of_link += 1;
                        }
                        '-' => {}
                        '7' => {}
                        'J' => {
                            sum_of_link += 1;
                        }
                        '0' => {}
                        _ => {}
                    }
                    if sum_of_link > 2 {
                        return Loops::Imposible;
                    }
                }
                _ => {}

        }
    }

    while !LIST_OF_CHANGE.lock().unwrap().is_empty() {
        let (i,j) = LIST_OF_CHANGE.lock().unwrap().remove(0);
            if board[i][j] == '.' || board[i][j] == '#' {
                continue;
            }
            let mut x = i;
            let mut y = j;
            let mut is_first = true;
            let (dx, dy) = start_from(board[x][y]);
            let mut x_from = (i as i32 + dx) as usize;
            let mut y_from = (j as i32 + dy) as usize;
            let mut sum_visited = 0i32;
            while !(x == i && y == j) || is_first {
                is_first = false;
                match board[x][y] {
                    '|' => {
                        if x - 1 == x_from {
                            x_from = x;
                            y_from = y;
                            x += 1;
                        } else {
                            x_from = x;
                            y_from = y;
                            x -= 1;
                        }
                    }
                    'F' => {
                        if x + 1 == x_from {
                            x_from = x;
                            y_from = y;
                            y += 1;
                        } else {
                            x_from = x;
                            y_from = y;
                            x += 1;
                        }
                    }
                    'L' => {
                        if x - 1 == x_from {
                            x_from = x;
                            y_from = y;
                            y += 1;
                        } else {
                            x_from = x;
                            y_from = y;
                            x -= 1;
                        }
                    }
                    '-' => {
                        if y - 1 == y_from {
                            x_from = x;
                            y_from = y;
                            y += 1;
                        } else {
                            x_from = x;
                            y_from = y;
                            y -= 1;
                        }
                    }
                    '7' => {
                        if x + 1 == x_from {
                            x_from = x;
                            y_from = y;
                            y -= 1;
                        } else {
                            x_from = x;
                            y_from = y;
                            x += 1;
                        }
                    }
                    'J' => {
                        if x - 1 == x_from {
                            x_from = x;
                            y_from = y;
                            y -= 1;
                        } else {
                            x_from = x;
                            y_from = y;
                            x -= 1;
                        }
                    }
                    '.' => break,
                    _ => {}
                }

                sum_visited += 1;
            }
            if x == i && j == y {
                if sum_visited + count_of_block == (board.len() * board[0].len()) as i32 {
                    return Loops::One;
                }
                return Loops::More;

        }
    }

    return Loops::None;
}

enum Loops {
    None,
    One,
    More,
    Imposible,
}

fn start_from(val: char) -> (i32, i32) {
    match val {
        '|' | '7' | 'F' => (1, 0),
        'J' | 'L' => (-1, 0),
        '-' => (0, -1),
        _ => (0, 0),
    }
}
