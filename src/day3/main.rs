use std::io::{BufRead, stdin};

// starting from 'start', look for '#'.
// if found, return the index '#', or -1 if not found
fn find_tree(line: &Vec<char>, start: usize) -> i32 {
    let mut i: usize = start;

    while i < line.len() && line[i] != '#' {
        i += 1;
    }

    if i >= line.len() { -1 } else { i as i32 }
}

fn solve(map: &Vec<Vec<char>>) -> i32 {
    let mut ans: i32 = 0;
    let mut i: i32 = 0;

    for line in map {
        let mut j: i32 = find_tree(&line, 0);

        while j != -1 {
            let mut k: i32 = find_tree(&line, (j + 1) as usize);

            // keep searching, it's possible that we discover a bigger square.
            while k != -1 {
                let d = k - j;

                let x: usize = (i + d) as usize;
                let mut y: usize = j as usize;
                if x < map.len() && y < map[0].len() && map[x][y] == '#' {
                    y = k as usize;

                    if x < map.len() && y < map[0].len() && map[x][y] == '#' {
                        // found a square of trees.
                        ans += 1;
                    }
                }

                k = find_tree(&line, (k + 1) as usize);
            }

            j = find_tree(&line, (j + 1) as usize);
        }
        i += 1;
    }

    ans
}

fn main() {
    let mut map: Vec<Vec<char>> = Vec::new();

    for line in stdin().lock().lines() {
        let line = line.unwrap();
        let row: Vec<char> = line.chars().collect();
        map.push(row);
    }

    println!("map {}x {}", map.len(), map[0].len());
    println!("answer is {}", solve(&map));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1_day3() {
        let rows = ["#..#", "....", "....", "#..#"];

        let grid: Vec<Vec<char>> = rows.iter().map(|row| row.chars().collect()).collect();
        assert_eq!(solve(&grid), 1);

        let input = ["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];
        let grid2: Vec<Vec<char>> = input.iter().map(|row| row.chars().collect()).collect();
        assert_eq!(solve(&grid2), 1);

        let input2 = ["#####", "#####", "#####", "#####", "#####"];
        let grid2: Vec<Vec<char>> = input2.iter().map(|row| row.chars().collect()).collect();
        assert_eq!(solve(&grid2), 30);
    }
}
