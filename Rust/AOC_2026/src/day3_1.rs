use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day3";
    let part: &str = "2";
    let solution_sample : i64 = 2;
    let solution_input : i64 = 402;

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


fn solve_puzzle(data : &Vec<String>) -> i64{

    let mut total_number_of_squares = 0;
    let total_height = data.len();
    for (row, line) in data.iter().enumerate() {

        // find the location of all "#" inside of the input
        let locs: Vec<usize> = line
            .char_indices()
            .filter_map(|(idx, c)| if c == '#' { Some(idx) } else { None })
            .collect();

        // For each of those locations, which would be top left of the square, find the top right and the bottomleft bottomright
        if locs.len()>1 {
            for idx in 0..locs.len() {
                for idx2 in idx+1..locs.len(){
                    // println!("{}, {}", locs[idx], locs[idx2]);

                    let square_width = locs[idx2]-locs[idx];
                    let new_y = row + square_width;

                    if new_y<total_height && data[new_y].as_bytes()[locs[idx]] == b'#' && data[new_y].as_bytes()[locs[idx2]] == b'#' {
                        total_number_of_squares += 1;
                    }
                }
            }
        }
    }

    total_number_of_squares
}