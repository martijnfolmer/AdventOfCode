use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;
use std::collections::HashMap;

use helpers::read_and_write::read_txt_file_to_vec;

pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day2";
    let part: &str = "2";
    let solution_sample : usize = 32;
    let solution_input : usize = 6217;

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
        .join("Sample5.txt");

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




fn solve_puzzle(data : &Vec<String>) -> usize{

    let mut dist_travelled :usize = 0;
    let program: Vec<char> = data.get(0).unwrap().chars().collect::<Vec<char>>();

    let mut six_dixt : HashMap<char, usize> = HashMap::new();
    six_dixt.insert('r', 0);
    six_dixt.insert('o', 1);
    six_dixt.insert('y', 2);
    six_dixt.insert('g', 3);
    six_dixt.insert('b', 4);
    six_dixt.insert('v', 5);


    let mut counter : HashMap<char, usize> = HashMap::new();
    for char in program{
        *counter.entry(char).or_insert(0) += 1;
    }

    let mut current_location : char = 'r';
    loop {
        dist_travelled += 6 * counter.get(&current_location).unwrap_or(&0);
        counter.remove(&current_location);
        if counter.keys().len() == 0{
            break;
        }

        // find the next location we want to go to (farthest away)
        let mut max_dist = 0;
        let mut max_next_location : char = 'r';

        let current_position = six_dixt[&current_location];
        for instruction in counter.keys(){
            let next_position = six_dixt[&instruction];

            if next_position >  current_position {
                if next_position - current_position > max_dist{
                    max_dist = next_position - current_position;
                    max_next_location = instruction.clone();
                }
            }
            else if next_position < current_position {
                if 6 - current_position + next_position > max_dist{
                    max_dist = 6 - current_position + next_position;
                    max_next_location = instruction.clone();
                }
            }
        }

        dist_travelled += max_dist;
        current_location = max_next_location;
        *counter.entry(current_location).or_insert(0) -= 1;

    }

    dist_travelled
}