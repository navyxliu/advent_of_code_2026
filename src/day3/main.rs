use std::collections::HashSet;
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

fn solve2(map: &Vec<Vec<char>>) -> i32 {
    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    let mut squares: HashSet<[(i32, i32); 4]> = HashSet::new();

    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if map[i][j] == '#' {
                trees.insert((i as i32, j as i32));
            }
        }
    }

    for (i, &(x1, y1)) in trees.iter().enumerate() {
        for &(x2, y2) in trees.iter().skip(i + 1) {
            // the delta vector
            let delta = (x2 - x1, y2 - y1);

            // rotation means 90' clockwise, it is equal to multiply matrix [[0, -1], [1, 0]]
            // rotate(d) = d * M = (d.1, -d.0)
            for rotated in [(delta.1, -delta.0), (-delta.1, delta.0)] {
                let third = (x2 + rotated.0, y2 + rotated.1);
                let fourth = (x1 + rotated.0, y1 + rotated.1);

                if trees.contains(&third) && trees.contains(&fourth) {
                    let mut corners = [(x1, y1), (x2, y2), third, fourth];
                    corners.sort_unstable();
                    // deduplicate square.
                    squares.insert(corners);
                }
            }
        }
    }

    squares.len() as i32
}

fn main() {
    let problem: i32 = std::env::args()
        .nth(1)
        .map(|arg| arg.parse())
        .transpose()
        .expect("argument must be an integer")
        .unwrap_or(1);

    let mut map: Vec<Vec<char>> = Vec::new();

    for line in stdin().lock().lines() {
        let line = line.unwrap();
        let row: Vec<char> = line.chars().collect();
        map.push(row);
    }

    println!("map {}x {}", map.len(), map[0].len());
    let ans = if problem == 1 {
        solve(&map)
    } else {
        solve2(&map)
    };
    println!("Prob#{} answer is {}", problem, ans);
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
        let grid: Vec<Vec<char>> = input.iter().map(|row| row.chars().collect()).collect();
        assert_eq!(solve(&grid), 1);

        let input = ["#####", "#####", "#####", "#####", "#####"];
        let grid: Vec<Vec<char>> = input.iter().map(|row| row.chars().collect()).collect();
        assert_eq!(solve(&grid), 30);

        let input = ["#.#.#", ".....", "#.#.#", ".....", "#.#.#"];
        let grid: Vec<Vec<char>> = input.iter().map(|row| row.chars().collect()).collect();
        assert_eq!(solve(&grid), 5);
    }

    #[test]
    fn test_solve2_counts_each_square_once() {
        let rows = ["#######"; 7];
        let grid: Vec<Vec<char>> = rows.iter().map(|row| row.chars().collect()).collect();

        assert_eq!(solve2(&grid), 196);
    }
}
