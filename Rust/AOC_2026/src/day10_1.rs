use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;
use helpers::pathfinding::{get_all_char_grid,path_distance_grid};
use helpers::algorithms::hungarian_min_cost_assignment;

pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day10";
    let part: &str = "1";
    let solution_sample : i64 = 48384;
    let solution_input : i64 = 56958648320;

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

    let mut all_grids: Vec<Vec<Vec<char>>> = Vec::new();
    let mut cur_grid: Vec<Vec<char>> = Vec::new();

    for line in data {
        if !line.is_empty() {
            cur_grid.push(line.chars().collect());
        } else if !cur_grid.is_empty() {
            all_grids.push(cur_grid);
            cur_grid = Vec::new();
        }
    }
    if !cur_grid.is_empty() {
        all_grids.push(cur_grid);
    }

    let mut total_distance : i64 = 1;

    for grid in all_grids {
        let robot_start_loc = get_all_char_grid(&grid, '@');
        let shelter_loc = get_all_char_grid(&grid, 'S');
        
        // Build distance matrix: dist_matrix[robot_idx][shelter_idx], where they can go
        let mut dist_matrix: Vec<Vec<Option<i32>>> = vec![vec![None; shelter_loc.len()]; robot_start_loc.len()];

        for (r_idx, &r_pos) in robot_start_loc.iter().enumerate() {
            for (s_idx, &s_pos) in shelter_loc.iter().enumerate() {
                dist_matrix[r_idx][s_idx] = path_distance_grid(&grid, r_pos, s_pos, '#');
            }
        }

        // find the least cost it would take
        if let Some(grid_min_dist) = hungarian_min_cost_assignment(&dist_matrix) {
            total_distance *= grid_min_dist as i64;
        } else {
            println!("Warning: No valid assignment found for a grid!");
        }
    }

    total_distance

}