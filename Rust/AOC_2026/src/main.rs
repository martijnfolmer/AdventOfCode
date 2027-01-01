use std::time::Instant;

pub mod day1_1;
pub mod day1_2;
pub mod day2_2;
pub mod day2_1;
pub mod day3_2;
pub mod day3_1;
pub mod day4_2;
pub mod day4_1;
pub mod day5_1;
pub mod day5_2;
pub mod day6_1;
pub mod day6_2;
pub mod day7_1;
pub mod day7_2;
pub mod day8_1;
pub mod day8_2;
pub mod day9_1;
pub mod day9_2;
pub mod day10_1;
pub mod day10_2;
pub mod day11_1;
pub mod day11_2;
pub mod day12_1;

/// Import functions from other directory
// use helpers::strings::random_string;


fn main() {
    let start = Instant::now();

    // Running the puzzles
    day1_1::run();
    day1_2::run();

    day2_1::run();
    day2_2::run();
    
    day3_1::run();
    day3_2::run();
    
    day4_1::run();
    day4_2::run();
    
    day5_1::run();
    day5_2::run();

    day6_1::run();
    day6_2::run();

    day7_1::run();
    day7_2::run();

    day8_1::run();
    day8_2::run();

    day9_1::run();
    day9_2::run();
    
    day10_1::run();
    day10_2::run();
    
    day11_1::run();
    day11_2::run();
    
    day12_1::run();
    
    let duration_puzzle = start.elapsed();
    println!("\nTotal execution time Advent Of Code 2026: {:?}", duration_puzzle);

}
