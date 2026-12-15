use std::collections::HashMap;
use std::io::{self, BufRead, Cursor};

fn solve<R: BufRead>(reader: R, reverse: bool) -> i64 {
    let mut counts: HashMap<i32, usize> = HashMap::new();

    for line in reader.lines().map_while(Result::ok) {
        if let Ok(num) = line.trim().parse::<i32>() {
            *counts.entry(num).or_insert(0) += 1;
        }
    }
    
    let mut freq_vec: Vec<(&i32, &usize)> = counts.iter().collect();

    // sort by frequency. 
    // tie-breaker: descending byu the number itself (b.0)
    freq_vec.sort_by(|a, b| b.1.cmp(a.1).then_with(|| b.0.cmp(a.0)));
    

    if reverse {
        freq_vec.reverse();
    }
    let mut ans:i64 = 1;
    
    // top-3 the most frequent number or the least frequent numbers if reverse is true
    for (num, count) in freq_vec.into_iter().take(3) {
        dbg!("Number: {}, Count: {}", num, count);
        ans *= *num as i64;
    }

    ans
}

fn main() {
    let input = io::read_to_string(io::stdin()).expect("Fail to read stdin");
    let ans = solve(Cursor::new(&input), false);
    println! ("answer is {}", ans);

    let ans2 = solve(Cursor::new(&input), true);
    println! ("answer is {} for least 3 frequent numbers", ans2);
}

#[cfg(test)]
mod tests {
    use super::* ;

    #[test]
    fn test1_day1_input() {
        let input = include_str!("input");
        
        assert_eq!(solve(Cursor::new(input), false), 281965740);
        assert_eq!(solve(Cursor::new(input), true), 143638748);
    }
}
