use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day2";
    let part: &str = "1";
    let solution_sample : i64 = 16;
    let solution_input : i64 = 3716;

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

    let six:&str = "roygbv";
    let six_chars : Vec<char> = six.chars().collect();
    let mut pos:usize = 0;
    let program: Vec<char> = data.get(0).unwrap().chars().collect::<Vec<char>>();

    for char in program{
        loop {
            pos += 1;
            let char_from_size = six_chars.get(pos % 6).unwrap();
            if char_from_size == &char {
                break;
            }
        }
    }
    pos as i64
}