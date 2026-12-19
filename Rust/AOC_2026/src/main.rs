use std::time::Instant;

pub mod day1_1;

/// Import functions from other directory
// use helpers::strings::random_string;


fn main() {
    let start = Instant::now();

    // Running the puzzles
    day1_1::run();

    let duration_puzzle = start.elapsed();
    println!("\nTotal execution time Advent Of Code 2026: {:?}", duration_puzzle);

}
