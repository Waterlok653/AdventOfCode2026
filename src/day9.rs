use crate::day9::Loops::More;
use ascent::aggregators::sum;
use ascent::hashbrown::HashSet;
use std::collections::VecDeque;
use std::fs;

pub fn part1() -> i64 {
    let input = fs::read_to_string(
        "/home/yoanndediesbach/Documents/prog/AoC/AdventOfCode2026/src/inputs/day9.txt",
    )
    .expect("Error reading the file");

    let mut pile: VecDeque<(usize, usize, char)> = VecDeque::new();
    let mut list_of_change: VecDeque<(usize, usize)> = VecDeque::new();

    let inputs = input.split("\n");

    let mut board: Vec<Vec<char>> = Vec::new();

    for line in inputs {
        let mut new_line: Vec<char> = Vec::new();
        for cell in line.chars() {
            new_line.push(cell);
        }
        board.push(new_line);
    }
    let mut unions: Vec<usize> = Vec::new();
    let mut unions_size: Vec<usize> = Vec::new();
    let mut operation_on_union: VecDeque<(usize, usize, usize, usize)> = VecDeque::new();

    find_value(&mut board, true, &mut list_of_change, &mut pile, false, 0, &mut unions, &mut unions_size, &mut operation_on_union);

    let mut result = 0i64;

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            result += (get_value_for_op(board[i][j]) * (1 + i as i64 + (j as i64 * 1000i64)));
            print!("{}", board[i][j]);
        }
        println!();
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

    let mut pile: VecDeque<(usize, usize, char)> = VecDeque::new();
    let mut list_of_change: VecDeque<(usize, usize)> = VecDeque::new();

    let mut board: Vec<Vec<char>> = Vec::new();
    let mut sum_of_block = 0;
    for line in inputs {
        let mut new_line: Vec<char> = Vec::new();
        for cell in line.chars() {
            new_line.push(cell);
        }
        board.push(new_line);
    }

    let mut unions: Vec<usize> = Vec::new();
    let mut unions_size: Vec<usize> = Vec::new();

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            if board[i][j] == '#' {
                sum_of_block += 1;
            } else if board[i][j] != '.' {
                list_of_change.push_back((i, j));
            }
            unions.push(i * board[0].len() + j);
            unions_size.push(1);
        }
    }
    let mut operation_on_union: VecDeque<(usize, usize, usize, usize)> = VecDeque::new();
    find_value(&mut board, true, &mut list_of_change, &mut pile, true, 0, &mut unions, &mut unions_size, &mut operation_on_union);


    for i in 0..board.len() {
        for j in 0..board[i].len() {
            print!("{}", board[i][j]);
        }
        println!();
    }

    finde_pavement(
        sum_of_block,
        &mut board,
        0,
        0,
        1,
        0,
        0,
        &mut list_of_change,
        &mut pile,
        &mut unions,
        &mut unions_size,
        &mut operation_on_union,
    );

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

fn push_to_list_of_change(x: usize, y: usize, list_of_change: &mut VecDeque<(usize, usize)>) {
    list_of_change.push_back((x, y));
}

fn find_value(
    board: &mut Vec<Vec<char>>,
    should_check_all: bool,
    list_of_change: &mut VecDeque<(usize, usize)>,
    pile: &mut VecDeque<(usize, usize, char)>,
    is_pt2: bool,
    count_of_block: i32,
    unions: &mut Vec<usize>,
    unions_size: &mut Vec<usize>,
    operation_on_union: &mut VecDeque<(usize, usize, usize, usize)>,
) {
    let mut did_change = true;
    if should_check_all {
        while did_change {
            did_change = false;
            for i in 0..board.len() {
                for j in 0..board[i].len() {
                    finde_value_at_x_y(board, &mut did_change, i, j, list_of_change, pile);
                }
            }
        }
        if is_pt2 {
            for i in 0..board.len() - 1 {
                for j in 0..board[i].len() - 1 {
                    if board[i][j] == '.'
                        && board[i][j + 1] == '.'
                        && board[i + 1][j] == '.'
                        && board[i + 1][j + 1] == '.'
                    {
                        let mut x0j1 = 0;
                        let mut x0j2 = 0;
                        let mut x3j1 = 0;
                        let mut x3j2 = 0;

                        let mut x1j0 = 0;
                        let mut x2j0 = 0;
                        let mut x1j3 = 0;
                        let mut x2j3 = 0;
                        if i != 0 {
                            match board[i - 1][j] {
                                '|' | '7' | 'F' => x0j1 += 1,
                                '.' => break,
                                _ => {}
                            }
                            match board[i - 1][j + 1] {
                                '|' | '7' | 'F' => x0j2 += 1,
                                '.' => break,
                                _ => {}
                            }
                        }
                        if i + 1 != board.len() - 1 {
                            match board[i + 2][j] {
                                '|' | 'J' | 'L' => x3j1 += 1,
                                '.' => break,
                                _ => {}
                            }
                            match board[i + 2][j + 1] {
                                '|' | 'J' | 'L' => x3j2 += 1,
                                '.' => break,
                                _ => {}
                            }
                        }
                        if j != 0 {
                            match board[i][j - 1] {
                                '-' | 'L' | 'F' => x1j0 += 1,
                                '.' => break,
                                _ => {}
                            }
                            match board[i + 1][j - 1] {
                                '-' | 'L' | 'F' => x2j0 += 1,
                                '.' => break,
                                _ => {}
                            }
                        }
                        if j + 1 != board[i].len() - 1 {
                            match board[i][j + 2] {
                                '-' | 'J' | '7' => x1j3 += 1,
                                '.' => break,
                                _ => {}
                            }
                            match board[i + 1][j + 2] {
                                '-' | 'J' | '7' => x2j3 += 1,
                                '.' => break,
                                _ => {}
                            }
                        }
                        let sum = x0j1 + x0j2 + x1j3 + x1j0 + x2j3 + x2j0 + x3j1 + x3j2;
                        match sum {
                            2 => {
                                let mut rotate = 0;
                                let mut take_u = true;
                                match (x0j1, x0j2, x1j3, x1j0, x2j3, x2j0, x3j1, x3j2) {
                                    (1, 1, _, _, _, _, _, _) => {}
                                    (_, _, _, _, _, _, 1, 1) => {
                                        rotate = 2;
                                    }
                                    (_, _, _, 1, _, 1, _, _) => {
                                        rotate = 1;
                                    }
                                    (_, _, 1, _, 1, _, _, _) => {
                                        rotate = 3;
                                    }
                                    (1, _, _, _, _, _, 1, _) => {
                                        take_u = false;
                                        rotate = 3;
                                    }
                                    (_, 1, _, _, _, _, _, 1) => {
                                        take_u = false;
                                        rotate = 1;
                                    }
                                    (_, _, 1, 1, _, _, _, _) => {
                                        take_u = false;
                                        rotate = 0;
                                    }
                                    (_, _, _, _, 1, 1, _, _) => {
                                        take_u = false;
                                        rotate = 2;
                                    }
                                    _ => {}
                                }
                                let u = [['|', '|'], ['L', 'J']];
                                let n = [['7', 'F'], ['L', 'J']];
                                for k in i..=i + 1 {
                                    for l in j..=j + 1 {
                                        let mut x = k - i;
                                        let mut y = l - j;
                                        if rotate > 1 {
                                            x = i + 1 - k;
                                        }
                                        if rotate % 2 == 1 {
                                            y = j + 1 - l;
                                        }
                                        if take_u {
                                            apply_move(board, k, l, u[x][y], pile, list_of_change);
                                        } else {
                                            apply_move(board, k, l, n[x][y], pile, list_of_change);
                                        }
                                    }
                                }
                            }
                            4 => {
                                let mut rotate = 0;
                                let mut take_i = true;
                                match (x0j1, x0j2, x1j3, x1j0, x2j3, x2j0, x3j1, x3j2) {
                                    (1, 1, _, _, _, _, 1, 1) => {}
                                    (_, _, 1, 1, 1, 1, _, _) => {
                                        rotate = 1;
                                    },
                                    (_, _, 1, 1, _, _, 1, 1) => {
                                        take_i = false;
                                        rotate = 0;
                                    },
                                    (_, 1, _, 1, _, 1, _, 1) => {
                                        take_i = false;
                                        rotate = 1;
                                    },
                                    (1, 1, _, _, 1, 1, _, _) => {
                                        take_i = false;
                                        rotate = 2;
                                    },
                                    (1, _, 1, _, 1, _, 1, _) => {
                                        take_i = false;
                                        rotate = 3;
                                    },
                                    _ => {}
                                }

                                let I = [['|', '|'], ['|', '|']];
                                let U = [['L', 'J'], ['F', '7']];
                                let N = [['-', '-'], ['F', '7']];
                                let F = [['7', 'F'], ['|', '|']];
                                let mut is_1_ok = false;
                                let mut is_2_ok = false;
                                let nb_op_un = operation_on_union.len();
                                let nb_op_mv = pile.len();
                                for m in 0..=1 {
                                    for k in i..=i + 1 {
                                        for l in j..=j + 1 {
                                            let mut x = k - i;
                                            let mut y = l - j;
                                            if rotate > 1 {
                                                x = i + 1 - k;
                                            }
                                            if rotate % 2 == 1 {
                                                y = j + 1 - l;
                                            }
                                            if take_i {
                                                if m == 0 {
                                                    apply_move(
                                                        board,
                                                        k,
                                                        l,
                                                        I[x][y],
                                                        pile,
                                                        list_of_change,
                                                    );
                                                } else {
                                                    apply_move(
                                                        board,
                                                        k,
                                                        l,
                                                        U[x][y],
                                                        pile,
                                                        list_of_change,
                                                    );
                                                }
                                            }
                                            else{
                                                if m == 0 {
                                                    apply_move(
                                                        board,
                                                        k,
                                                        l,
                                                        N[x][y],
                                                        pile,
                                                        list_of_change,
                                                    );
                                                } else {
                                                    apply_move(
                                                        board,
                                                        k,
                                                        l,
                                                        F[x][y],
                                                        pile,
                                                        list_of_change,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    match containe_a_loop(
                                        board,
                                        count_of_block,
                                        list_of_change,
                                        unions,
                                        unions_size,
                                        operation_on_union,
                                    ) {
                                        Loops::None => {
                                            if m == 0 {
                                                is_1_ok = true;
                                            } else {
                                                is_2_ok = true;
                                            }
                                        }
                                        Loops::More => {
                                            if m == 0 {
                                                is_1_ok = false;
                                            } else {
                                                is_2_ok = false;
                                            }
                                        }
                                        Loops::Impossible => {
                                            println!("IMPOSIBLE XNFKOIG");
                                        }
                                    }
                                    undo_opperation_on_union(
                                        operation_on_union,
                                        (operation_on_union.len() - nb_op_un) as i32,
                                        unions,
                                        unions_size,
                                    );
                                    undo_moves(
                                        board,
                                        (pile.len() - nb_op_mv) as i32,
                                        pile,
                                        list_of_change,
                                    );
                                }
                                for k in i..=i + 1 {
                                    for l in j..=j + 1 {
                                        let mut x = k - i;
                                        let mut y = l - j;
                                        if rotate > 1 {
                                            x = i + 1 - k;
                                        }
                                        if rotate % 2 == 1 {
                                            y = j + 1 - l;
                                        }
                                        if take_i {
                                            if !is_2_ok {
                                                apply_move(
                                                    board,
                                                    k,
                                                    l,
                                                    I[x][y],
                                                    pile,
                                                    list_of_change,
                                                );
                                            }
                                            if !is_1_ok {
                                                apply_move(
                                                    board,
                                                    k,
                                                    l,
                                                    U[x][y],
                                                    pile,
                                                    list_of_change,
                                                );
                                            }
                                        }
                                        else{
                                            if !is_2_ok {
                                                apply_move(
                                                    board,
                                                    k,
                                                    l,
                                                    N[x][y],
                                                    pile,
                                                    list_of_change,
                                                );
                                            }
                                            if !is_1_ok {
                                                apply_move(
                                                    board,
                                                    k,
                                                    l,
                                                    F[x][y],
                                                    pile,
                                                    list_of_change,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {
                                println!("IMPOSIBLE XNKOIG");
                                return;
                            }
                        }
                    }
                }
            }
        }
    } else {
        let mut list_of_change_local: Vec<(usize, usize)> = Vec::new();
        while !list_of_change.is_empty() {
            let (i, j) = list_of_change.pop_front().unwrap();
            if i != 0 {
                finde_value_at_x_y(board, &mut did_change, i - 1, j, list_of_change, pile);
            }
            if i != board.len() - 1 {
                finde_value_at_x_y(board, &mut did_change, i + 1, j, list_of_change, pile);
            }
            if j != 0 {
                finde_value_at_x_y(board, &mut did_change, i, j - 1, list_of_change, pile);
            }
            if j != board[i].len() - 1 {
                finde_value_at_x_y(board, &mut did_change, i, j + 1, list_of_change, pile);
            }
            list_of_change_local.push((i, j));
        }
        for x in list_of_change_local {
            list_of_change.push_back(x);
        }
    }
}

fn finde_value_at_x_y(
    board: &mut Vec<Vec<char>>,
    did_change: &mut bool,
    i: usize,
    j: usize,
    list_of_change: &mut VecDeque<(usize, usize)>,
    pile: &mut VecDeque<(usize, usize, char)>,
) {
    if board[i][j] != '.' {
        return;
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
            apply_move(board, i, j, '|', pile, list_of_change);
            *did_change = true;
        }
        (false, true, false, true) => {
            apply_move(board, i, j, '-', pile, list_of_change);
            *did_change = true;
        }
        (false, true, true, false) => {
            apply_move(board, i, j, 'F', pile, list_of_change);
            *did_change = true;
        }
        (false, false, true, true) => {
            apply_move(board, i, j, '7', pile, list_of_change);
            *did_change = true;
        }
        (true, true, false, false) => {
            apply_move(board, i, j, 'L', pile, list_of_change);
            *did_change = true;
        }
        (true, false, false, true) => {
            apply_move(board, i, j, 'J', pile, list_of_change);
            *did_change = true;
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
            apply_move(board, i, j, '|', pile, list_of_change);
            *did_change = true;
        }
        (_, true, _, true) => {
            apply_move(board, i, j, '-', pile, list_of_change);
            *did_change = true;
        }
        (_, true, true, _) => {
            apply_move(board, i, j, 'F', pile, list_of_change);
            *did_change = true;
        }
        (_, _, true, true) => {
            apply_move(board, i, j, '7', pile, list_of_change);
            *did_change = true;
        }
        (true, true, _, _) => {
            apply_move(board, i, j, 'L', pile, list_of_change);
            *did_change = true;
        }
        (true, _, _, true) => {
            apply_move(board, i, j, 'J', pile, list_of_change);
            *did_change = true;
        }
        _ => {}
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
    list_of_change: &mut VecDeque<(usize, usize)>,
    pile: &mut VecDeque<(usize, usize, char)>,
    unions: &mut Vec<usize>,
    unions_size: &mut Vec<usize>,
    operation_on_union: &mut VecDeque<(usize, usize, usize, usize)>,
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

    let nb_of_change = pile.len();
    let nb_of_union_change = operation_on_union.len();
    find_value(board, false, list_of_change, pile, true, count_of_block, unions, unions_size, operation_on_union);
    match containe_a_loop(
        board,
        count_of_block,
        list_of_change,
        unions,
        unions_size,
        operation_on_union,
    ) {
        Loops::None => {}
        Loops::More => {
            if unions_size[find_on_unions(unions, 0)] + count_of_block as usize
                == board.len() * board[0].len()
            {
                return true;
            }
            undo_moves(
                board,
                (pile.len() - nb_of_change) as i32,
                pile,
                list_of_change,
            );
            undo_opperation_on_union(
                operation_on_union,
                (operation_on_union.len() - nb_of_union_change) as i32,
                unions,
                unions_size,
            );
            list_of_change.clear();
            return false;
        }
        Loops::Impossible => {
            undo_moves(
                board,
                (pile.len() - nb_of_change) as i32,
                pile,
                list_of_change,
            );
            undo_opperation_on_union(
                operation_on_union,
                (operation_on_union.len() - nb_of_union_change) as i32,
                unions,
                unions_size,
            );
            list_of_change.clear();
            return false;
        }
    }

    if board[x][y] != '.' {
        if finde_pavement(
            count_of_block,
            board,
            x,
            y,
            x_from,
            y_from,
            sum_visited,
            list_of_change,
            pile,
            unions,
            unions_size,
            operation_on_union,
        ) {
            return true;
        }

        undo_moves(
            board,
            (pile.len() - nb_of_change) as i32,
            pile,
            list_of_change,
        );

        undo_opperation_on_union(
            operation_on_union,
            (operation_on_union.len() - nb_of_union_change) as i32,
            unions,
            unions_size,
        );
        list_of_change.clear();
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
        undo_moves(
            board,
            (pile.len() - nb_of_change) as i32,
            pile,
            list_of_change,
        );

        undo_opperation_on_union(
            operation_on_union,
            (operation_on_union.len() - nb_of_union_change) as i32,
            unions,
            unions_size,
        );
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
                apply_move(board, x, y, '|', pile, list_of_change);
            }
            (_, true, _, true) => {
                apply_move(board, x, y, '-', pile, list_of_change);
            }
            (_, true, true, _) => {
                apply_move(board, x, y, 'F', pile, list_of_change);
            }
            (_, _, true, true) => {
                apply_move(board, x, y, '7', pile, list_of_change);
            }
            (true, true, _, _) => {
                apply_move(board, x, y, 'L', pile, list_of_change);
            }
            (true, _, _, true) => {
                apply_move(board, x, y, 'J', pile, list_of_change);
            }
            _ => {}
        }

        if finde_pavement(
            count_of_block,
            board,
            x,
            y,
            x_from,
            y_from,
            sum_visited,
            list_of_change,
            pile,
            unions,
            unions_size,
            operation_on_union,
        ) {
            return true;
        }
        undo_moves(board, 1, pile, list_of_change);
    } else if sum_of_need == 1 {
        if need_connect_bottom {
            if can_connect_right {
                apply_move(board, x, y, 'F', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
            if can_connect_top {
                apply_move(board, x, y, '|', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
            if can_connect_left {
                apply_move(board, x, y, '7', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
        }
        if need_connect_top {
            if can_connect_right {
                apply_move(board, x, y, 'L', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
            if can_connect_left {
                apply_move(board, x, y, 'J', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
            if can_connect_bottom {
                apply_move(board, x, y, '|', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
        }
        if need_connect_right {
            if can_connect_top {
                apply_move(board, x, y, 'L', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
            if can_connect_left {
                apply_move(board, x, y, '-', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
            if can_connect_bottom {
                apply_move(board, x, y, 'F', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
        }
        if need_connect_left {
            if can_connect_right {
                apply_move(board, x, y, '-', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
            if can_connect_top {
                apply_move(board, x, y, 'J', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
            if can_connect_bottom {
                apply_move(board, x, y, '7', pile, list_of_change);
                if finde_pavement(
                    count_of_block,
                    board,
                    x,
                    y,
                    x_from,
                    y_from,
                    sum_visited,
                    list_of_change,
                    pile,
                    unions,
                    unions_size,
                    operation_on_union,
                ) {
                    return true;
                }
                undo_moves(board, 1, pile, list_of_change);
            }
        }
    }

    undo_moves(
        board,
        (pile.len() - nb_of_change) as i32,
        pile,
        list_of_change,
    );

    undo_opperation_on_union(
        operation_on_union,
        (operation_on_union.len() - nb_of_union_change) as i32,
        unions,
        unions_size,
    );
    false
}

fn undo_opperation_on_union(
    operation_on_union: &mut VecDeque<(usize, usize, usize, usize)>,
    mut nb: i32,
    unions: &mut Vec<usize>,
    unions_size: &mut Vec<usize>,
) {
    while nb > 0 {
        //operation_on_union.push_front((top,current,unions_size[top],unions[current]));
        //union_on_unions(unions, unions_size, operation_on_union, current, right);
        //unions[current] = unions[right];
        let (x, current, old_sum, old_current) = operation_on_union.pop_front().unwrap();
        unions_size[x] = old_sum;
        unions[current] = old_current;
        nb -= 1;
    }
}
fn find_on_unions(unions: &mut Vec<usize>, mut val: usize) -> usize {
    while val != unions[val] {
        val = unions[val];
    }
    val
}
fn union_on_unions(
    unions: &mut Vec<usize>,
    unions_size: &mut Vec<usize>,
    operation_on_union: &mut VecDeque<(usize, usize, usize, usize)>,
    val1: usize,
    val2: usize,
) {
    let u1 = find_on_unions(unions, val1);
    let u2 = find_on_unions(unions, val2);

    if u1 == u2 {
        return;
    }
    operation_on_union.push_front((u2, u1, unions_size[u2], unions[u1]));
    if unions_size[u2] as i64 + unions_size[u1] as i64 > i32::MAX as i64 {
        let m = u2 + 1;
    }
    unions_size[u2] += unions_size[u1];
    unions[u1] = unions[u2];
}
fn containe_a_loop(
    board: &Vec<Vec<char>>,
    count_of_block: i32,
    list_of_change: &mut VecDeque<(usize, usize)>,
    unions: &mut Vec<usize>,
    unions_size: &mut Vec<usize>,
    operation_on_union: &mut VecDeque<(usize, usize, usize, usize)>,
) -> Loops {
    let mut list_of_change_local: VecDeque<(usize, usize)> = VecDeque::new();
    while !list_of_change.is_empty() {
        let (i, j) = list_of_change.pop_front().unwrap();
        list_of_change_local.push_back((i, j));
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
                        return Loops::Impossible;
                    }
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {}
                    '-' => {}
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {}
                    '0' => {}
                    _ => {}
                }

                match left {
                    '#' => {}
                    '|' => {}
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {
                        return Loops::Impossible;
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
                        return Loops::Impossible;
                    }
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {}
                    _ => {}
                }

                match bottom {
                    '#' => {}
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {}
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {}
                    '7' => {}
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {}
                    _ => {}
                }
            }
            '|' => {
                match top {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {}
                    'F' => {}
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {}
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match left {
                    '#' => {}
                    '|' => {}
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {
                        return Loops::Impossible;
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
                        return Loops::Impossible;
                    }
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {}
                    _ => {}
                }

                match bottom {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {}
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {}
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {}
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }
            }
            'F' => {
                match top {
                    '#' => {}
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {}
                    '-' => {}
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {}
                    '0' => {}
                    _ => {}
                }

                match left {
                    '#' => {}
                    '|' => {}
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {}
                    'J' => {}
                    '0' => {}
                    _ => {}
                }

                match right {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {}
                    '7' => {}
                    'J' => {}
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match bottom {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {}
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {}
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {}
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }
            }
            'L' => {
                match top {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {}
                    'F' => {}
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {}
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match left {
                    '#' => {}
                    '|' => {}
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {}
                    'J' => {}
                    '0' => {}
                    _ => {}
                }

                match right {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {}
                    '7' => {}
                    'J' => {}
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match bottom {
                    '#' => {}
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {}
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {}
                    '7' => {}
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {}
                    _ => {}
                }
            }
            '-' => {
                match top {
                    '#' => {}
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {}
                    '-' => {}
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {}
                    '0' => {}
                    _ => {}
                }

                match left {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {}
                    'L' => {}
                    '-' => {}
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match right {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {}
                    '7' => {}
                    'J' => {}
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match bottom {
                    '#' => {}
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {}
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {}
                    '7' => {}
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {}
                    _ => {}
                }
            }
            '7' => {
                match top {
                    '#' => {}
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {}
                    '-' => {}
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {}
                    '0' => {}
                    _ => {}
                }

                match left {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {}
                    'L' => {}
                    '-' => {}
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match right {
                    '#' => {}
                    '|' => {}
                    'F' => {}
                    'L' => {}
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {}
                    _ => {}
                }

                match bottom {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {}
                    'F' => {
                        return Loops::Impossible;
                    }
                    'L' => {}
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {}
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }
            }
            'J' => {
                match top {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {}
                    'F' => {}
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {}
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match left {
                    '#' => {
                        return Loops::Impossible;
                    }
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {}
                    'L' => {}
                    '-' => {}
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {
                        return Loops::Impossible;
                    }
                    _ => {}
                }

                match right {
                    '#' => {}
                    '|' => {}
                    'F' => {}
                    'L' => {}
                    '-' => {
                        return Loops::Impossible;
                    }
                    '7' => {
                        return Loops::Impossible;
                    }
                    'J' => {
                        return Loops::Impossible;
                    }
                    '0' => {}
                    _ => {}
                }

                match bottom {
                    '#' => {}
                    '|' => {
                        return Loops::Impossible;
                    }
                    'F' => {}
                    'L' => {
                        return Loops::Impossible;
                    }
                    '-' => {}
                    '7' => {}
                    'J' => {
                        return Loops::Impossible;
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
                    return Loops::Impossible;
                }
            }
            _ => {}
        }
    }

    'by_change: while !list_of_change_local.is_empty() {
        let (i, j) = list_of_change_local.pop_front().unwrap();
        if board[i][j] == '.' || board[i][j] == '#' {
            continue;
        }
        let mut right = 0;
        let mut bottom = 0;
        let mut left = 0;
        let mut top = 0;
        let mut current = (i) * board[0].len() + j;
        if i != 0 {
            top = (i - 1) * board[0].len() + j;
        }
        if j != 0 {
            left = i * board[0].len() + (j - 1);
        }
        if i != board.len() - 1 {
            bottom = (i + 1) * board[0].len() + j;
        }
        if j != board[i].len() - 1 {
            right = i * board[0].len() + (j + 1);
        }
        let mut have_a_loop = false;
        match board[i][j] {
            '|' => {
                if find_on_unions(unions, top) == find_on_unions(unions, bottom)
                    && find_on_unions(unions, current) != find_on_unions(unions, top)
                {
                    have_a_loop = true;
                }
                if board[i - 1][j] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, top);
                }
                if board[i + 1][j] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, bottom);
                }
            }
            'F' => {
                if find_on_unions(unions, right) == find_on_unions(unions, bottom)
                    && find_on_unions(unions, current) != find_on_unions(unions, right)
                {
                    have_a_loop = true;
                }
                if board[i][j + 1] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, right);
                }
                if board[i + 1][j] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, bottom);
                }
            }
            'L' => {
                if find_on_unions(unions, right) == find_on_unions(unions, top)
                    && find_on_unions(unions, current) != find_on_unions(unions, right)
                {
                    have_a_loop = true;
                }
                if board[i][j + 1] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, right);
                }
                if board[i - 1][j] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, top);
                }
            }
            '-' => {
                if find_on_unions(unions, right) == find_on_unions(unions, left)
                    && find_on_unions(unions, current) != find_on_unions(unions, left)
                {
                    have_a_loop = true;
                }
                if board[i][j + 1] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, right);
                }
                if board[i][j - 1] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, left);
                }
            }
            '7' => {
                if find_on_unions(unions, left) == find_on_unions(unions, bottom)
                    && find_on_unions(unions, current) != find_on_unions(unions, left)
                {
                    have_a_loop = true;
                }
                if board[i][j - 1] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, left);
                }
                if board[i + 1][j] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, bottom);
                }
            }
            'J' => {
                if find_on_unions(unions, left) == find_on_unions(unions, top)
                    && find_on_unions(unions, current) != find_on_unions(unions, left)
                {
                    have_a_loop = true;
                }
                if board[i][j - 1] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, left);
                }
                if board[i - 1][j] != '.' {
                    union_on_unions(unions, unions_size, operation_on_union, current, top);
                }
            }
            '.' => continue,
            _ => {}
        }
        if have_a_loop {
            return More;
        }
    }

    return Loops::None;
}

enum Loops {
    None,
    More,
    Impossible,
}

fn start_from(val: char) -> (i32, i32) {
    match val {
        '|' | '7' | 'F' => (1, 0),
        'J' | 'L' => (-1, 0),
        '-' => (0, -1),
        _ => (0, 0),
    }
}

fn apply_move(
    board: &mut Vec<Vec<char>>,
    x: usize,
    y: usize,
    letter: char,
    pile: &mut VecDeque<(usize, usize, char)>,
    list_of_change: &mut VecDeque<(usize, usize)>,
) {
    pile.push_front((x, y, board[x][y]));
    board[x][y] = letter;
    push_to_list_of_change(x, y, list_of_change);
}
fn undo_moves(
    board: &mut Vec<Vec<char>>,
    mut nb_of_step_to_remove: i32,
    pile: &mut VecDeque<(usize, usize, char)>,
    list_of_change: &mut VecDeque<(usize, usize)>,
) {
    while nb_of_step_to_remove > 0 {
        let (x, y, letter) = pile.pop_front().unwrap();
        board[x][y] = letter;
        push_to_list_of_change(x, y, list_of_change);
        nb_of_step_to_remove -= 1;
    }
}
