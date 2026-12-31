use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;
use std::collections::HashMap;

use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day9";
    let part: &str = "1";
    let solution_sample : i64 = 1853455;
    let solution_input : i64 = 8117765593;

    let current_dir: PathBuf = env::current_dir().expect("Failed to get current directory");
    let base_dir: &Path = current_dir
        .ancestors()
        .nth(2)
        .expect("Failed to find AdventOfCode root directory");

    let input_path: PathBuf = base_dir
        .join("Puzzles")
        .join("2026")
        .join(current_day)
        .join("Input.txt");

    let sample_path: PathBuf = base_dir
        .join("Puzzles")
        .join("2026")
        .join(current_day)
        .join("Sample1.txt");

    // Convert PathBuf -> &str
    let input_path_str: &str = input_path.to_str().expect("Invalid UTF-8 path");
    let sample_path_str: &str = sample_path.to_str().expect("Invalid UTF-8 path");

    println!("\nWorking on {}, part {}", current_day, part);

    // sample
    let _input_sample: Vec<String> = read_txt_file_to_vec(sample_path_str);
    let sol = solve_puzzle(&_input_sample);
    println!("Solution to sample : {}, real solution {}, valid {}", sol, solution_sample, sol == solution_sample);

    // input solution
    let _input_puzzle1: Vec<String> = read_txt_file_to_vec(input_path_str);
    let sol = solve_puzzle(&_input_puzzle1);
    println!("Solution to puzzle : {}, real solution {}, valid {}", sol, solution_input, sol == solution_input);

    let duration_puzzle = start.elapsed();
    println!("Total execution time of this part: {:?}", duration_puzzle);

}

type Coord = (i64, i64);
type Connection = (Coord, Coord);

fn solve_puzzle(data : &Vec<String>) -> i64{

    let mut time_to_print: HashMap<char, i64> = HashMap::new();
    time_to_print.insert('|', 2);  // vertical
    time_to_print.insert('-', 3);  // horizontal
    time_to_print.insert('F', 5);  // connect down and right
    time_to_print.insert('7', 7);  // connect left and down
    time_to_print.insert('L', 11); // connect up and right
    time_to_print.insert('J', 13); // connect up and left

    // All connections (stored in both orders for order-independent lookup)
    let mut connection: HashMap<Connection, char> = HashMap::new();
    let pairs = [
        (((1, 0), (0, -1)), 'L'),
        (((0, -1), (-1, 0)), 'J'),
        (((-1, 0), (0, 1)), '7'),
        (((0, 1), (1, 0)), 'F'),
        (((1, 0), (-1, 0)), '-'),
        (((0, -1), (0, 1)), '|'),
    ];
    for ((d1, d2), ch) in pairs {
        connection.insert((d1, d2), ch);
        connection.insert((d2, d1), ch);
    }

    let mut connected: HashMap<Coord, Vec<char>> = HashMap::new();
    connected.insert((1, 0), vec!['-', '7', 'J', '.']);  // right
    connected.insert((0, -1), vec!['|', 'F', '7', '.']); // up
    connected.insert((-1, 0), vec!['-', 'F', 'L', '.']); // left
    connected.insert((0, 1), vec!['|', 'L', 'J', '.']);  // down

    let all_directions: Vec<Coord> = vec![(1, 0), (-1, 0), (0, -1), (0, 1)];

    // Convert input into a mutable 2D char grid
    let mut grid: Vec<Vec<char>> = data.iter().map(|line| line.chars().collect()).collect();
    let height = grid.len();
    let width = grid[0].len();

    // Try to find all the locations where we can connect, until there are none more we
    // can fill in
    loop {
        let mut changed = false;

        // Collect all remaining '.' coordinates
        let mut all_to_solve: Vec<(usize, usize)> = Vec::new();
        for (y, row) in grid.iter().enumerate() {
            for (x, &ch) in row.iter().enumerate() {
                if ch == '.' {
                    all_to_solve.push((x, y));
                }
            }
        }

        if all_to_solve.is_empty() {
            break;
        }

        for (x, y) in all_to_solve {
            let mut valid_connections: Vec<(Coord, char)> = Vec::new();

            for &direction in &all_directions {
                let xco = x as i64 + direction.0;
                let yco = y as i64 + direction.1;

                if xco < 0 || xco >= width as i64 || yco < 0 || yco >= height as i64 {
                    continue;
                }

                let cur_char = grid[yco as usize][xco as usize];
                if connected.get(&direction).unwrap().contains(&cur_char) {
                    valid_connections.push((direction, cur_char));
                }
            }

            // Case 1: Exactly 2 possible connections -> connect them
            if valid_connections.len() == 2 {
                let d1 = valid_connections[0].0;
                let d2 = valid_connections[1].0;
                if let Some(&pipe) = connection.get(&(d1, d2)) {
                    grid[y][x] = pipe;
                    changed = true;
                }
            }
            // Case 2: 3 or more possible connections -> check for 2 non-'.' neighbors
            else if valid_connections.len() >= 3 {
                let non_dot: Vec<Coord> = valid_connections
                    .iter()
                    .filter(|(_, ch)| *ch != '.')
                    .map(|(dir, _)| *dir)
                    .collect();

                if non_dot.len() == 2 {
                    if let Some(&pipe) = connection.get(&(non_dot[0], non_dot[1])) {
                        grid[y][x] = pipe;
                        changed = true;
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    // This works!
    let mut total_time: i64 = 0;
    for (row, line) in grid.iter().enumerate() {
        for (col, ch) in line.iter().enumerate() {
            let factor = 1 + (row as i64) + ((col as i64) * 1000);
            total_time += time_to_print.get(ch).unwrap_or(&0) * factor;
        }
    }
    total_time

}