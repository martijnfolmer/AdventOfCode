use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;
use helpers::aoc::split_by_char;
use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day5";
    let part: &str = "2";
    let solution_sample : i64 = 35332647;
    let solution_input : i64 = 42224328;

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


    let all_buttons: Vec<&str> = split_by_char(&data[0], ' ');

    // Initial values
    let mut all_reachable_num : HashSet<String> = HashSet::new();
    all_reachable_num.insert(String::from("0"));
    let mut queue : VecDeque<String> = VecDeque::new();
    queue.push_back(String::from("0"));


    while queue.len() > 0 {
        let current_value : String = queue.pop_front().unwrap();
        for command in &all_buttons{
            let next_value = process_operations(&[command], &current_value);
            if !all_reachable_num.contains(&next_value){
               all_reachable_num.insert(next_value.clone());
                queue.push_back(next_value.clone());
            }
        }
    }

    all_reachable_num
        .iter()
        .map(|s| s.parse::<usize>().unwrap() as i64)
        .sum()

}



fn process_operations(operations: &[&str], current_number : &String) -> String {
    let mut number_to_change = String::from(current_number);

    for &raw_op in operations {
        // Strip '[' and ']'
        let operation = raw_op.trim_matches(|c| c == '[' || c == ']');

        if let Some((from, to)) = operation.split_once("->") {
            replace_number(&mut number_to_change, from, to);
        } else if let Some(val) = operation.strip_prefix('*') {
            let num = val.parse::<i64>().unwrap();
            multiply_number(&mut number_to_change, num);
        } else if let Some(val) = operation.strip_prefix('/') {
            let num = val.parse::<i64>().unwrap();
            divide_number(&mut number_to_change, num);
        } else if operation == "oct" {
            create_octal(&mut number_to_change);
        } else if operation == "bksp" {
            backspace(&mut number_to_change);
        } else {
            append_number(&mut number_to_change, operation);
        }
    }

    number_to_change
}

/// All operations
fn append_number(current_number: &mut String, number_to_add: &str) {
    if current_number == "0" {
        current_number.clear();
    }
    if current_number.len() < 4 {
        current_number.push_str(number_to_add);
    }
}

fn multiply_number(current_number: &mut String, number_to_multiply: i64) {
    let mut current_int = current_number.parse::<i64>().unwrap();

    if current_int * number_to_multiply <= 9999 {
        current_int *= number_to_multiply;
    }
    *current_number = current_int.to_string() // Dereference the current_number and change it
}

fn divide_number(current_number: &mut String, divisor: i64) {
    let current_int = current_number.parse::<i64>().unwrap();
    let result = current_int.div_euclid(divisor);

    *current_number = result.to_string();
}

fn replace_number(current_number: &mut String, replace_from: &str, replace_to: &str) {
    let replaced = current_number.replace(replace_from, replace_to);
    *current_number = replaced.parse::<i64>().unwrap().to_string();
}

fn create_octal(current_number: &mut String) {
    let mut current_int = current_number.parse::<u64>().unwrap();
    current_int = to_octal_num(current_int);
    if current_int<=9999 {
        *current_number = current_int.to_string()
    }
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
