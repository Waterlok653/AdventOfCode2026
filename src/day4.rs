pub fn part1(input: &str) -> i32 {
    let inputs = input.lines();
    let mut sum = 0;
    for bar_code in inputs {
        let mut is_correct = false;

        //from spliting it in size of one to the max
        for i in 1..=bar_code.len() as i32 {
            let mut is_not_correct = false;
            //every statring position
            for k in 0..i {
                let mut j = k;
                let mut char = '?';
                //while we are not at the end
                while j < bar_code.len() as i32 {
                    //is the current char NOT a ? or  the last is NOT a ? or they are NOT the same
                    if !(char == '?'
                        || bar_code.as_bytes()[j as usize] as char == '?'
                        || bar_code.as_bytes()[(j) as usize] as char == char)
                    {
                        is_not_correct = true;
                        break;
                    }
                    //if the last is a ? we change it
                    if char == '?' {
                        char = bar_code.as_bytes()[(j) as usize] as char;
                    }

                    j += i;
                }
                if is_not_correct {
                    break;
                }
                if k == i - 1 {
                    is_correct = true;
                }
            }
            if is_correct {
                println!("{}+{}={}", i, sum, i + sum);
                sum += i;
                break;
            }
        }
    }
    sum
}
pub fn part2(input: &str) -> i32 {
    let bar_code = input.replace("\n", "");
    let mut sum = 0;
    let mut is_correct = false;

    //from spliting it in size of one to the max
    for i in 1..=bar_code.len() as i32 {
        let mut is_not_correct = false;
        //every statring position
        for k in 0..i {
            let mut j = k;
            let mut char = '?';
            //while we are not at the end
            while j < bar_code.len() as i32 {
                //is the current char NOT a ? or  the last is NOT a ? or they are NOT the same
                if !(char == '?'
                    || bar_code.as_bytes()[j as usize] as char == '?'
                    || bar_code.as_bytes()[(j) as usize] as char == char)
                {
                    is_not_correct = true;
                    break;
                }
                //if the last is a ? we change it
                if char == '?' {
                    char = bar_code.as_bytes()[(j) as usize] as char;
                }

                j += i;
            }
            if is_not_correct {
                break;
            }
            if k == i - 1 {
                is_correct = true;
            }
        }
        if is_correct {
            println!("{}+{}={}", i, sum, i + sum);
            sum += i;
            break;
        }
    }
    sum
}
