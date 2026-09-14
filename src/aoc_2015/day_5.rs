use fancy_regex::Regex;

fn is_vowels(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

pub fn first_star(_input: &str) -> i32 {
    let mut result: i32 = 0;
    for line in _input.lines() {
        let mut vowels: i32 = 0;
        let mut has_double_letter: bool = false;
        let mut has_forbidden_strings: bool = false;
        for c in line.chars() {
            if is_vowels(c) {
                vowels += 1;
            }
            if line.contains(&format!("{}{}", c, c)) {
                has_double_letter = true;
            }
            if line.contains("ab") ||
                line.contains("cd") ||
                line.contains("pq") ||
                line.contains("xy") {
                has_forbidden_strings = true;
                break;
            }
        }

        if vowels >= 3 && has_double_letter && !has_forbidden_strings {
            result += 1;
        }
    }
    result
}

pub fn bonus_star(_input: &str) -> i32 {
    let mut result: i32 = 0;
    let re1 = Regex::new(r"(..).*\1").unwrap();
    let re2 = Regex::new(r"(.).\1").unwrap();
    for line in _input.lines() {
        if re1.is_match(line).unwrap() && re2.is_match(line).unwrap() {
            result += 1;
        }
    }
    result
}