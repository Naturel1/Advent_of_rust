use md5;
pub fn first_star(_input: &str) -> i32 {
    let digest = md5::compute(_input);
    let mut hash: String = format!("{:x}", digest);
    let mut i: i32 = 0;
    while !hash.starts_with("00000") {
        let new_input = format!("{}{}", _input, i);
        let new_digest = md5::compute(new_input);
        hash = format!("{:x}", new_digest);
        i += 1;
    }
    i - 1
}
pub fn bonus_star(_input: &str) -> i32 {
    let digest = md5::compute(_input);
    let mut hash: String = format!("{:x}", digest);
    let mut i: i32 = 0;
    while !hash.starts_with("000000") {
        let new_input = format!("{}{}", _input, i);
        let new_digest = md5::compute(new_input);
        hash = format!("{:x}", new_digest);
        i += 1;
    }
    i - 1
}
