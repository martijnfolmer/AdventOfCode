use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day4";
    let part: &str = "1";
    let solution_sample : i64 = 16;
    let solution_input : i64 = 1989;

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
        .join("Sample2.txt");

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

    let mut tot_string: String = "".to_owned();
    for line in data{
        tot_string.push_str(line);
    }
    let score = get_smallest_repeating_pattern_score(&tot_string);

    score
}



/// for a pattern of length len to be valid, every non-? character at index i must match the non-? character at i % len
/// So it guesses the length of the minimum pattern we need, which will be somewhere between 1 and length of the line
/// For each known letter, check if any previous letters will contradict the given length
fn get_smallest_repeating_pattern_score(line: &str) -> i64 {
    let chars: Vec<char> = line.chars().collect();  // get all characters of the line
    let n = chars.len();
    // let letters: [char; 6] = ['r', 'g', 'b', 'o', 'y', 'v']; // unneeded, we know each letter belongs to this

    // Try every possible pattern length from shortest (1) to full line (n)
    'outer: for len in 1..=n {
        let mut pattern: Vec<Option<char>> = vec![None; len]; // empty pattern

        for (i, &c) in chars.iter().enumerate() { // step through each position in the string
            if c == '?' { // we are only interested in filled in, so we continue on ?
                continue;
            }

            let slot = i % len; // so our position should match to the first part
            match pattern[slot] {
                None => pattern[slot] = Some(c),  // if the slot in the pattern is still None, we input this letter into it
                Some(existing) if existing != c => continue 'outer, // Conflict! Try next len
                Some(_) => {} // the slot already holds the letter c, so nothing conflicts, and we continue
            }
        }

        // If we get here, every non-'?' aligns with a valid pattern of length len
        return len as i64;
    }

    n as i64
}