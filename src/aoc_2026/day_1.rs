use std::collections::HashMap;

fn import_input(input: &str) -> Vec<i32> {
    input.lines().map(|line| line.parse::<i32>().unwrap()).collect()
}

pub fn first_star(input: &str) -> i32 {
    let linput: Vec<i32> = import_input(input);
    let mut counter: HashMap<i32, usize> = HashMap::new();
    for x in linput {
        *counter.entry(x).or_insert(0) += 1;
    }
    let mut top: Vec<(i32, usize)> = counter.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1));
    top.truncate(3);
    top.iter().map(|(x, _)| *x).product()
}

pub fn bonus_star(input: &str) -> i32 {
    let linput: Vec<i32> = import_input(input);
    let mut counter: HashMap<i32, usize> = HashMap::new();
    for x in linput {
        *counter.entry(x).or_insert(0) += 1;
    }
    let mut top: Vec<(i32, usize)> = counter.into_iter().collect();
    top.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then_with(|| a.0.cmp(&b.0))
    });    top.truncate(3);
    top.iter().map(|(x, _)| *x).product()
}