use std::collections::{HashSet};
use std::env;
use std::path::{Path, PathBuf};
use std::time::Instant;

use helpers::aoc::{permutations_with_replacement_non_fixed_length, split_by_char};
use helpers::read_and_write::read_txt_file_to_vec;

pub fn run() {
    let start = Instant::now();

    let current_day: &str = "Day5";
    let part: &str = "1";
    let solution_sample: i64 = 4268;
    let solution_input: i64 = 14845;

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
    let all_buttons: Vec<&str> = split_by_char(&data[0], ' ');

    // Get all permutations of non-fixed length
    let total_permutations: Vec<Vec<&str>> =
        permutations_with_replacement_non_fixed_length(&all_buttons, 3);

    // for each permutation, get all numbers that come after it
    let mut set_numbers: HashSet<u64> = HashSet::new();
    for permutation in &total_permutations {
        let result = process_operations(permutation);
        set_numbers.insert(result);
    }

    // Get the total
    let total: u64 = set_numbers.iter().sum();
    total as i64
}

fn process_operations(operations: &[&str]) -> u64 {
    let mut current_number = String::from("0");

    for &raw_op in operations {
        // Strip '[' and ']'
        let operation = raw_op.trim_matches(|c| c == '[' || c == ']');

        if let Some((from, to)) = operation.split_once("->") {
            replace_number(&mut current_number, from, to);
        } else if let Some(val) = operation.strip_prefix('*') {
            let num = val.parse::<i32>().unwrap();
            multiply_number(&mut current_number, num);
        } else if let Some(val) = operation.strip_prefix('/') {
            let num = val.parse::<i32>().unwrap();
            divide_number(&mut current_number, num);
        } else if operation == "oct" {
            create_octal(&mut current_number);
        } else if operation == "bksp" {
            backspace(&mut current_number);
        } else {
            append_number(&mut current_number, operation);
        }
    }

    current_number.parse::<u64>().unwrap()
}

/// All operations
fn append_number(current_number: &mut String, number_to_add: &str) {
    if current_number == "0" {
        current_number.clear();
    }
    current_number.push_str(number_to_add);
}

fn multiply_number(current_number: &mut String, number_to_multiply: i32) {
    let mut current_int = current_number.parse::<i32>().unwrap();

    current_int *= number_to_multiply;
    *current_number = current_int.to_string() // Dereference the current_number and change it
}

fn divide_number(current_number: &mut String, divisor: i32) {
    let current_int = current_number.parse::<i32>().unwrap();
    let result = current_int.div_euclid(divisor);

    *current_number = result.to_string();
}

fn replace_number(current_number: &mut String, replace_from: &str, replace_to: &str) {
    *current_number = current_number.replace(replace_from, replace_to);
}

fn create_octal(current_number: &mut String) {
    let mut current_int = current_number.parse::<u64>().unwrap();
    current_int = to_octal_num(current_int);
    *current_number = current_int.to_string()
}

/// Turn a decimal number to an octal representation
fn to_octal_num(mut n: u64) -> u64 {
    let mut octal = 0;
    let mut place = 1;

    while n > 0 {
        let remainder = n % 8;
        octal += remainder * place;
        n /= 8;
        place *= 10;
    }

    octal
}

fn backspace(current_number: &mut String) {
    if current_number.len() <= 1 {
        *current_number = "0".to_string();
    } else {
        current_number.pop();
    }
}
