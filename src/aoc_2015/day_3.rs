pub fn first_star(_input: &str) -> i32 {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut result: Vec<(i32, i32)> = vec![(x, y)];

    for c in _input.chars() {
        match c {
            '>' => x += 1,
            '<' => x -= 1,
            '^' => y += 1,
            'v' => y -= 1,
            _ => {}
        }
        if !result.contains(&(x, y)) {
            result.push((x, y));
        }
    }

    result.len() as i32
}
pub fn bonus_star(_input: &str) -> i32 {
    let mut x_santa: i32 = 0;
    let mut y_santa: i32 = 0;
    let mut x_robot: i32 = 0;
    let mut y_robot: i32 = 0;
    let mut turn: bool = true;
    let mut result: Vec<(i32, i32)> = vec![(x_santa, y_santa)];

    for c in _input.chars() {
        if turn {
            match c {
                '>' => x_santa += 1,
                '<' => x_santa -= 1,
                '^' => y_santa += 1,
                'v' => y_santa -= 1,
                _ => {}
            }
            turn = false;
            if !result.contains(&(x_santa, y_santa)) {
                result.push((x_santa, y_santa));
            }
        } else {
            match c {
                '>' => x_robot += 1,
                '<' => x_robot -= 1,
                '^' => y_robot += 1,
                'v' => y_robot -= 1,
                _ => {}
            }
            turn = true;
            if !result.contains(&(x_robot, y_robot)) {
                result.push((x_robot, y_robot));
            }
        }
    }
    result.len() as i32
}
