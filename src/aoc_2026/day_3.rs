fn import_as_map(input: &str) -> Vec<Vec<char>> {
    let mut result: Vec<Vec<char>> = Vec::new();
    let lines: Vec<&str> = input.trim().lines().collect();
    for line in lines {
        let chars: Vec<char> = line.chars().collect();
        result.push(chars);
    }
    result
}
pub fn first_star(input: &str) -> i32 {
    let mut result: i32 = 0;
    let map: Vec<Vec<char>> = import_as_map(input);
    let height = map.len();
    let width = map[0].len();

    for y1 in 0..height - 1 {
        for x1 in 0..width - 1 {
            if map[y1][x1] != '#' {
                continue;
            }
            let mut size: usize = 1;
            while y1 + size < height && x1 + size < width {
                if map[y1 + size][x1 + size] == '#'
                    && map[y1][x1 + size] == '#'
                    && map[y1 + size][x1] == '#'
                {
                    result += 1;
                }
                size += 1;
            }
        }
    }
    result
}
pub fn bonus_star(input: &str) -> i32 {
    let mut result: i32 = 0;
    let map: Vec<Vec<char>> = import_as_map(input);
    let height = map.len();
    let width = map[0].len();

    for y1 in 0..height - 1 {
        for x1 in 0..width - 1 {
            if map[y1][x1] != '#' {
                continue;
            }
            let mut size: usize = 1;
            while y1 + size < height && x1 + size < width {
                if map[y1 + size][x1 + size] == '#'
                    && map[y1][x1 + size] == '#'
                    && map[y1 + size][x1] == '#'
                {
                    result += 1;
                }
                if size > 1
                    && map[y1 + size][x1 + size] == '#'
                    && map[y1][x1 + size] == '#'
                    && map[y1 + size][x1] == '#'
                {
                    result += 1;
                }
                size += 1;
            }
        }
    }
    result
}