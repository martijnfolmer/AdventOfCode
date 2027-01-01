use std::env;
use std::path::{Path, PathBuf};
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;

pub fn run() {
    let start = Instant::now();

    let current_day: &str = "Day11";
    let part: &str = "1";
    let solution_sample: i64 = 3545;
    let solution_input: i64 = 25520871;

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
    println!(
        "Solution to sample : {}, real solution {}, valid {}",
        sol,
        solution_sample,
        sol == solution_sample
    );

    // input solution
    let _input_puzzle1: Vec<String> = read_txt_file_to_vec(input_path_str);
    let sol = solve_puzzle(&_input_puzzle1);
    println!(
        "Solution to puzzle : {}, real solution {}, valid {}",
        sol,
        solution_input,
        sol == solution_input
    );

    let duration_puzzle = start.elapsed();
    println!("Total execution time of this part: {:?}", duration_puzzle);
}

fn solve_puzzle(data: &Vec<String>) -> i64 {
    let mut acc: i64 = 2026;

    for line in data {
        let parts: Vec<&str> = line.split(" ").collect();

        if !check_if_conditional_passes(acc, &parts) {
            continue;
        }

        let add_or_substract = parts[3];
        if add_or_substract == "+" {
            if parts[2] == "acc" {
                acc += parts[4].parse::<i64>().unwrap();
            } else {
                acc += parts[2].parse::<i64>().unwrap();
            }
        }
        else if add_or_substract == "-" {
            if parts[2] == "acc" {
                acc = acc - parts[4].parse::<i64>().unwrap();
            } else {
                acc = parts[2].parse::<i64>().unwrap() - acc;
            }
        }
    }

    acc
}

fn check_if_conditional_passes(acc: i64, parts: &Vec<&str>) -> bool {
    if parts.len() <= 5 {
        return true;
    }

    if parts[7] == ">" {
        if parts[6] == "acc" {
            return acc > parts[8].parse::<i64>().unwrap();
        } else {
            return parts[8].parse::<i64>().unwrap() > acc;
        }
    }
    else {
        if parts[6] == "acc" {
            return acc < parts[8].parse::<i64>().unwrap();
        } else {
            return parts[8].parse::<i64>().unwrap() < acc;
        }
    }

    true
}
