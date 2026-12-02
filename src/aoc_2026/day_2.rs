use std::collections::HashMap;

pub fn first_star(input: &str) -> i32 {
    let way: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut i: usize = 0;
    for x in input.trim().chars() {
        i += 1;
        while way[i % way.len()] != x {
            println!("{} - {}", way[i%way.len()], x);
            i += 1;
        }
    }
    i as i32
}

pub fn bonus_star(input: &str) -> i32 {
    let counter: HashMap<char, i32> = input.trim().chars().fold(HashMap::new(), |mut acc, c| {*acc.entry(c).or_insert(0) += 1;acc});
    let mut result: i32 = 0;
    if counter.contains_key(&'r') {
        result += counter[&'r'] * 6;
    }
    result -= 1;
    if counter.contains_key(&'o') {
        result += counter[&'o'] * 6;
    }
    result -= 1;
    if counter.contains_key(&'y') {
        result += counter[&'y'] * 6;
    }
    result -= 1;
    if counter.contains_key(&'g') {
        result += counter[&'g'] * 6;
    }
    result -= 1;
    if counter.contains_key(&'b') {
        result += counter[&'b'] * 6;
    }
    result -= 1;
    if counter.contains_key(&'v') {
        result += counter[&'v'] * 6;
    }
    result
}