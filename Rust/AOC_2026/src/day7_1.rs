use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;
use std::collections::HashMap;

use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day7";
    let part: &str = "1";
    let solution_sample : &str = "10185,13797";
    let solution_input : &str = "10599,11485";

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


fn solve_puzzle(data : &Vec<String>) -> String{

    let mut is_at: Vec<Vec<&str>> = Vec::new();
    let mut from: Vec<Vec<&str>> = Vec::new();
    let mut between: Vec<Vec<&str>> = Vec::new();
    let mut coor: HashMap<&str, Vec<i64>> = HashMap::new(); // coordinate

    for line in data {
        let parts: Vec<&str> = line.split(' ').collect();

        // sort them into "is at", "from" and "between"
        if parts.contains(&"at") {
            is_at.push(parts);
        } else if parts.contains(&"from") {
            from.push(parts);
        } else if parts.contains(&"between") {
            between.push(parts);
        }
    }

    for line in is_at {
        let mut vec_coor: Vec<i64> = Vec::new();
        let coor_get = line[3].split(",").collect::<Vec<&str>>();
        vec_coor.push(coor_get[0].parse().unwrap());
        vec_coor.push(coor_get[1].parse().unwrap());
        coor.insert(line[0], vec_coor);
    }

    // Just loop until we eventually find the coordinate of shovel
    loop {
        // Process from and remove entries that succeed (retain returns false)
        from.retain(|line| {
            let start = line[4];
            if coor.contains_key(start) {
                let mut vec_coor: Vec<i64> = Vec::new();
                let coor_get = line[2].split(",").collect::<Vec<&str>>();
                vec_coor.push(coor_get[0].parse().unwrap());
                vec_coor.push(coor_get[1].parse().unwrap());
                vec_coor[0] += coor[start][0];
                vec_coor[1] += coor[start][1];
                coor.insert(line[0], vec_coor);
                false // Done with this entry, remove it from from
            } else {
                true // Dependency missing, keep it for the next pass
            }
        });

        // Process between and remove entries that succeed (retain returns false)
        between.retain(|line| {
            let between1 = line[3];
            let between2 = line[5];
            if coor.contains_key(between1) && coor.contains_key(between2) {
                let mut vec_coor: Vec<i64> = Vec::new();
                let coor_between1 = coor.get(between1).unwrap();
                let coor_between2 = coor.get(between2).unwrap();
                vec_coor.push((coor_between1[0] + coor_between2[0]) / 2);
                vec_coor.push((coor_between1[1] + coor_between2[1]) / 2);
                coor.insert(line[0], vec_coor);
                false // Done with this entry, remove it from between
            } else {
                true // Dependency missing, keep it for the next pass, try with new information
            }
        });

        if coor.contains_key("SHOVEL") {
            break;
        }

        // Break when all elements have been processed
        if from.is_empty() && between.is_empty() {
            break;
        }
    }

    format!("{},{}", coor["SHOVEL"][0], coor["SHOVEL"][1])
}