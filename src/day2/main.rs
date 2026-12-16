use std::collections::HashMap;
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

fn color_char(idx: i32) -> Option<char> {
    let colors: &str = "roygbv";

    if idx >= 0 && idx < colors.len() as i32 {
        Some(colors.chars().nth(idx as usize).unwrap())
    } else {
        None
    }
}

fn distance(current: i32, value: i32) -> i32 {
    if value == current {
        6
    } else {
        (value - current + 6) % 6
    }
}

// calculate the dis
// calculate the distance from input program.
// program is a list of colors.
fn solve(input: &str) -> i32 {
    let mut ans: i32 = 0;
    let mut current: i32 = 0; // initial state is 'red'

    for ch in input.chars() {
        let value = color_value(ch).expect("Invalid color");
        ans += distance(current, value);
        current = value;
    }

    ans
}

// Elves's greedy algorithm.
fn solve2(input: &str) -> i32 {
    let mut counts: HashMap<char, usize> = HashMap::new();

    let mut total: i32 = 0;

    for ch in input.chars() {
        *counts.entry(ch).or_insert(0) += 1;
        total += 1;
    }

    let mut new_program: String = String::new();
    let mut current: i32 = 0; // initial state is 'red'
    let mut ans: i32 = 0;

    let mut i: i32 = 0;
    while i < total {
        let mut selected: i32 = 0;
        let mut selected_ch: char = 'r';
        let mut max: i32 = -1;

        for j in 0..6 {
            let ch = color_char(j).unwrap();
            let count = *counts.get(&ch).unwrap_or(&0) as i32;
            let d = distance(current, j);
            if count > 0 && d > max {
                max = d;
                selected = j;
                selected_ch = ch;
            }
        }

        *counts
            .get_mut(&selected_ch)
            .expect("selected color should be in counts") -= 1;
        current = selected;
        new_program.push(color_char(selected).unwrap());
        i += 1;
        ans += max;
    }
    dbg!(new_program);
    ans
}

fn main_1() {
    let input = io::read_to_string(io::stdin()).expect("Fail to read stdin");
    let ans = solve(input.trim());
    println!("answer is {}", ans);
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("Fail to read stdin");

    let ans2 = solve2(input.trim());
    println!("answer2 is {}", ans2);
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

    #[test]
    fn test2_day2_input() {
        assert_eq!(solve2("rybryb"), 32);
        assert_eq!(solve2("vrvbvg"), 33);
        assert_eq!(solve2("groovyyoyo"), 55);
        assert_eq!(solve2("roygbvroygbvroygbv"), 103);
    }
}
