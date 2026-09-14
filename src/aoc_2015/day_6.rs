#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    TurnOff,
    TurnOn,
    Toggle,
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: u16,
    y: u16,
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operation: Operation,
    start: Point,
    end: Point,
}

impl Instruction {
    fn parse(line: &str) -> Option<Self> {
        let (operation, rest) = if let Some(rest) = line.strip_prefix("turn on ") {
            (Operation::TurnOn, rest)
        } else if let Some(rest) = line.strip_prefix("turn off ") {
            (Operation::TurnOff, rest)
        } else if let Some(rest) = line.strip_prefix("toggle ") {
            (Operation::Toggle, rest)
        } else {
            return None;
        };

        let (start_str, end_str) = rest.split_once(" through ")?;

        let start = Self::parse_point(start_str)?;
        let end = Self::parse_point(end_str)?;

        Some(Instruction { operation, start, end })
    }

    fn parse_point(s: &str) -> Option<Point> {
        let (x_str, y_str) = s.split_once(",")?;
        let x: u16 = x_str.parse().ok()?;
        let y: u16 = y_str.parse().ok()?;
        Some(Point { x, y })
    }
}
pub fn first_star(_input: &str) -> i32 {
    let mut led_matric: Vec<Vec<i32>> = vec![vec![0; 1000]; 1000];

    for line in _input.lines() {
        let instruction: Instruction = Instruction::parse(line).expect("Failed to parse instruction");
        for y in instruction.start.y..=instruction.end.y {
            for x in instruction.start.x..=instruction.end.x {
                match instruction.operation {
                    Operation::TurnOn => led_matric[y as usize][x as usize] = 1,
                    Operation::TurnOff => led_matric[y as usize][x as usize] = 0,
                    Operation::Toggle => led_matric[y as usize][x as usize] = 1 - led_matric[y as usize][x as usize],
                }
            }
        }
    }

    led_matric.iter().flatten().sum()
}

pub fn bonus_star(_input: &str) -> i32 {
    let mut led_matric: Vec<Vec<i32>> = vec![vec![0; 1000]; 1000];

    for line in _input.lines() {
        let instruction: Instruction = Instruction::parse(line).expect("Failed to parse instruction");
        for y in instruction.start.y..=instruction.end.y {
            for x in instruction.start.x..=instruction.end.x {
                match instruction.operation {
                    Operation::TurnOn => led_matric[y as usize][x as usize] += 1,
                    Operation::TurnOff => if led_matric[y as usize][x as usize] > 0 { led_matric[y as usize][x as usize] -= 1 },
                    Operation::Toggle => led_matric[y as usize][x as usize] += 2,
                }
            }
        }
    }

    led_matric.iter().flatten().sum()
}
