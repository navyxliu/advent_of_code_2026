use std::collections::HashMap;
use std::io::{self, BufRead};

fn solve<R: BufRead>(reader: R) -> i64 {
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
    
    let mut ans:i64 = 1;
    // top-3 the most frequent number
    for (num, count) in freq_vec.into_iter().take(3) {
        dbg!("Number: {}, Count: {}", num, count);
        ans *= *num as i64;
    }

    ans
}

fn main() {
    let stdin = io::stdin();
    let ans = solve(stdin.lock());
    println! ("answer is {}", ans)
}

#[cfg(test)]
mod tests {
    use super::* ;
    use std::io::Cursor;

    #[test]
    fn test1_day1_input() {
        let input = include_str!("input");
        let cursor = Cursor::new(input);
        assert_eq!(solve(cursor), 281965740);
    }
}
