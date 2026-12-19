use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;

use std::collections::HashMap;

use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day1";
    let part: &str = "1";
    let solution_sample : i64 = 186276;
    let solution_input : i64 = 39288496;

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

    let mut counter : HashMap<&str, usize> = HashMap::new();
    for line in data{
        *counter.entry(line).or_insert(0) += 1; // Add 0 if it is not already there. * dereferences it
    }

    // Sort the counter
    let mut sorted: Vec<(&&str, &usize)> = counter.iter().collect();

    // Sort ascending by value. The .then_with is for tie breaking by value if iteration is the largest
    // we compare a.1 to b.1 (which just sorts the values)
    sorted.sort_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)));

    // Get the largest 3 values
    let largest_3 : Vec<_> = sorted.iter().rev().take(3).collect(); // Reverse the list and take the first 3

    let mut tot_val : i64 = 1;
    for val in largest_3{
        tot_val *= val.0.parse::<i64>().unwrap();  // Parse to i64 and multiply with current total
    }

    tot_val
}