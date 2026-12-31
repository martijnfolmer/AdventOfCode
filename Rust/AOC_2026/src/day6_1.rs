use std::path::{Path, PathBuf};
use std::collections::{HashMap, HashSet};
use std::env;
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;
use helpers::aoc::split_by_char;
use helpers::pathfinding::node_distance_node_graph;

pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day6";
    let part: &str = "1";
    let solution_sample : usize = 6;
    let solution_input : usize = 256;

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


fn solve_puzzle(data: &Vec<String>) -> usize {

    // Create the node graph
    let node_graph: HashMap<&str, HashSet<&str>> = create_node_graph(data);

    // Find all corners (2 neighbours)
    let all_corners: Vec<&str> = node_graph
        .iter()
        .filter_map(|(&node, neighbors)| (neighbors.len() == 2).then_some(node))
        .collect();

    // find all the distances to the other nodes using the found corners
    let corner_distances: HashMap<&str, HashMap<&str, u64>> = all_corners
        .iter()
        .map(|&corner| (corner, node_distance_node_graph(&node_graph, corner)))
        .collect();

    // Figure out which node has the maximum distance for the corners
    let max_dist_to_corner: HashMap<&str, u64> = node_graph
        .keys()
        .filter_map(|&node| {
            corner_distances
                .values()
                .filter_map(|dists| dists.get(node).copied())
                .max()
                .map(|max_d| (node, max_d))
        })
        .collect();

    let minimum_distance = *max_dist_to_corner
        .values()
        .min()
        .expect("max_dist_to_corner is empty");

    let mut keys: Vec<&str> = max_dist_to_corner
        .iter()
        .filter_map(|(&key, &val)| (val == minimum_distance).then_some(key))
        .collect();


    let best = *keys.first().expect("no center node found");
    best.parse::<usize>().expect("node label is not a valid usize")
}

/// Create a bidirectional node graph, so each node has an entry, with a value of a set of nodes
/// that it can reach
fn create_node_graph(data : &Vec<String>) -> HashMap<&str, HashSet<&str>> {

    let mut all_nodes : HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in data{

        let parts = split_by_char(line, '-');

        let node1: &str = parts.get(0).unwrap();
        let nodelist : Vec<&str> = split_by_char(parts.get(1).unwrap(), ',');

        let entry = all_nodes.entry(node1).or_default();
        entry.extend(nodelist.iter().copied());
        for node in nodelist{
            all_nodes.entry(node).or_default().insert(node1);
        }

    }
    all_nodes
}
