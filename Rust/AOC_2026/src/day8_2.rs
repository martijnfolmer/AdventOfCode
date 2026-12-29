use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day8";
    let part: &str = "2";
    let solution_sample : &str = "edebcaac";
    let solution_input : &str = "vbtjwbpnjcjwbpnv";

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
    let sol = solve_puzzle(&_input_sample, 100000000000000);
    println!("Solution to sample : {}, real solution {}, valid {}", sol, solution_sample, sol == solution_sample);

    // input solution
    let _input_puzzle1: Vec<String> = read_txt_file_to_vec(input_path_str);
    let sol = solve_puzzle(&_input_puzzle1, 100000000000000);
    println!("Solution to puzzle : {}, real solution {}, valid {}", sol, solution_input, sol == solution_input);

    let duration_puzzle = start.elapsed();
    println!("Total execution time of this part: {:?}", duration_puzzle);

}


fn solve_puzzle(data : &Vec<String>, add : usize) -> String{

    let initial = data[0].split(' ').nth(1).unwrap().as_bytes();

    let mut password_start: usize = data[1].split(' ').nth(2).unwrap().parse().unwrap();
    password_start += add;

    let password_length: usize = data[2].split(' ').nth(2).unwrap().parse().unwrap();

    let l0 = initial.len();
    let start_idx = password_start - 1;

    let result: Vec<u8> = (start_idx..start_idx + password_length)
        .map(|mut idx| {
            while idx >= l0 {
                let rem = idx - l0;
                let k = ((8 * rem + 1).isqrt() - 1) / 2;
                let block_start = l0 + k * (k + 1) / 2;
                let d = idx - block_start;
                idx = 2 * k - d;
            }
            initial[idx]
        })
        .collect();

    String::from_utf8(result).unwrap()
}