use std::io::{self};

fn color_value(ch: char) -> Option<i32> {
    match ch {
        'r' => Some(0), // red
        'o' => Some(1), // orange
        'y' => Some(2), // yellow
        'g' => Some(3), // green
        'b' => Some(4), // blue
        'v' => Some(5), // violet
        _ => None,
    }
}
fn solve(input: &str) -> i32 {
    let mut ans: i32 = 0;
    let mut current: i32 = 0; // initial state is 'red'

    for ch in input.chars() {
        let value = color_value(ch).expect("Invalid color");
        let distance = if value == current {
            6
        } else {
            (value - current + 6) % 6
        };

        ans += distance;
        current = value;
    }

    ans
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("Fail to read stdin");
    let ans = solve(input.trim());
    println!("answer is {}", ans);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_day2_input() {
        assert_eq!(solve("obbvb"), 16);
        assert_eq!(solve("roygbv"), 11);
        assert_eq!(solve("vbgyor"), 30);
        assert_eq!(solve("vvvvvv"), 35);
    }
}
