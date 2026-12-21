use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;
use helpers::aoc::get_coordinates_of_char;

pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day3";
    let part: &str = "2";
    let solution_sample : i64 = 196;
    let solution_input : i64 = 1929;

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
        .join("Sample2.txt");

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


fn solve_puzzle(data : &Vec<String>) -> i64{

    let all_locs = get_coordinates_of_char(data, '#');

    let loc_set: HashSet<(isize, isize)> = all_locs.iter().copied().collect();
    let mut total_number_of_squares = 0;

    for (i, &(x1, y1)) in all_locs.iter().enumerate() {
        for &(x2, y2) in &all_locs[i + 1..] {
            let dx = x2 - x1;
            let dy = y2 - y1;

            if dx <= 0 {
                continue;
            }

            // Rotate 90 degrees clockwise in screen coordinates (x right, y down)
            let p3 = (x2 - dy, y2 + dx);
            let p4 = (x1 - dy, y1 + dx);

            if loc_set.contains(&p3) && loc_set.contains(&p4) {
                total_number_of_squares += 1;
            }
        }
    }

    total_number_of_squares
}