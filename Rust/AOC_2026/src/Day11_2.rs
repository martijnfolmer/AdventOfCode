use std::path::{Path, PathBuf};
use std::time::Instant;
use std::{cmp, env};

use helpers::read_and_write::read_txt_file_to_vec;

pub fn run() {
    let start = Instant::now();

    let current_day: &str = "Day11";
    let part: &str = "2";
    let solution_sample: i64 = 40;
    let solution_input: i64 = 272529317729202;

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

type Range = (i64, i64);

fn solve_puzzle(data: &Vec<String>) -> i64 {
    // Reverse, so we find ranges
    let mut ranges: Vec<Range> = Vec::new();
    ranges.push((2026, 2026));

    let mut lines = data.to_vec();
    lines.reverse();
    // find the ranges in the reverse that we need
    for line in lines {
        let parts: Vec<&str> = line.split(" ").collect();
        let l = parts[2];
        let op = parts[3];
        let r = parts[4];
        let mut cond: &str = "";
        let mut cond_val = 0;

        // Find the new ranges
        let mut new_ranges: Vec<Range> = Vec::new();

        if parts.len() > 5 {
            cond = parts[7];
            cond_val = parts[8].parse::<i64>().unwrap();
        }

        for range in ranges.iter() {
            let mut new_low: i64 = 0;
            let mut new_high: i64 = 0;

            if op == "+" {
                new_low = range.0 - r.parse::<i64>().unwrap();
                new_high = range.1 - r.parse::<i64>().unwrap();
            } else if op == "-" {
                new_low = l.parse::<i64>().unwrap() - range.1;
                new_high = l.parse::<i64>().unwrap() - range.0;
            }

            if cond == "<" {
                new_high = cmp::min(new_high, cond_val - 1);
            } else if cond == ">" {
                new_low = cmp::max(new_low, cond_val + 1);
            }

            if new_low <= new_high {
                new_ranges.push((new_low, new_high));
            }

            if cond == "<" && range.1 >= cmp::max(range.0, cond_val) {
                new_ranges.push((cmp::max(range.0, cond_val), range.1));
            }

            if cond == ">" && range.0 <= cmp::min(range.1, cond_val) {
                new_ranges.push((range.0, cmp::min(range.1, cond_val)));
            }
        }

        new_ranges.sort();
        let mut i = 0;
        loop {
            if (i + 1) >= new_ranges.len() {
                break;
            }

            let curr = new_ranges[i];
            let after = new_ranges[i + 1];

            if after.0 <= curr.1 + 1 {
                new_ranges[i] = (curr.0, cmp::max(curr.1, after.1));
                new_ranges.remove(i + 1);
            } else {
                i += 1;
            }
        }
        ranges = new_ranges.to_vec();
    }

    let mut tot: i64 = 0;
    for range in ranges {
        tot += range.1 - range.0 + 1;
    }
    tot
}
