use std::path::{Path, PathBuf};
use std::collections::{HashMap, HashSet};
use std::env;
use std::time::Instant;
use helpers::aoc::split_by_char;
use helpers::read_and_write::read_txt_file_to_vec;
use helpers::pathfinding::{node_graph_to_grid_coordinates};

#[derive(Debug)]
struct Coor(i32, i32);

pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day6";
    let part: &str = "2";
    let solution_sample : Coor = Coor(12,22);
    let solution_input : Coor = Coor(36,57);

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
    let mut original_coor : Vec<Coor> = Vec::new();
    original_coor.push(Coor(11, 20));
    original_coor.push(Coor(10, 22));
    original_coor.push(Coor(12, 20));
    let sol = solve_puzzle(&_input_sample, &original_coor, "7");
    println!("Solution to sample : {:?}, real solution {:?}, valid {}", sol, solution_sample, sol.0 == solution_sample.0 && sol.1 == solution_sample.1);

    // input solution
    let _input_puzzle1: Vec<String> = read_txt_file_to_vec(input_path_str);
    let mut original_coor : Vec<Coor> = Vec::new();
    original_coor.push(Coor(47, 30));
    original_coor.push(Coor(29, 59));
    original_coor.push(Coor(56, 35));
    let sol = solve_puzzle(&_input_puzzle1, &original_coor, "2026");
    println!("Solution to sample : {:?}, real solution {:?}, valid {}", sol, solution_input, sol.0 == solution_input.0 && sol.1 == solution_input.1);

    let duration_puzzle = start.elapsed();
    println!("Total execution time of this part: {:?}", duration_puzzle);

}



fn solve_puzzle(data : &Vec<String>, coor_list : &Vec<Coor>, _goal_node : &str) -> Coor {

    let mut known_coor : HashMap<&str, &Coor> = HashMap::new();
    known_coor.insert("1", coor_list.get(0).unwrap());
    known_coor.insert("2", coor_list.get(1).unwrap());
    known_coor.insert("3", coor_list.get(2).unwrap());


    // Create the node graph
    let node_graph: HashMap<&str, HashSet<&str>> = create_node_graph(data);

    // Create a grid coordinate system
    let all_coordinates : HashMap<&str, (u64, u64)> = node_graph_to_grid_coordinates(&node_graph);

    // Find the goal coordinate
    let goal_coordinate = find_coordinates(&all_coordinates, &known_coor, _goal_node);

    goal_coordinate.unwrap()
}

/// We need to find out if the grid is flipped, rotated, so these are the orientations that can
/// happen when we flip or rotate based on 2*flips * 4*90 degree rotations
fn get_orientations(x: i64, y: i64) -> [(i64, i64); 8] {
    [
        (x, y),
        (-x, y),
        (x, -y),
        (-x, -y),
        (y, x),
        (-y, x),
        (y, -x),
        (-y, -x),
    ]
}

///Given three real known coordinates (pixels), and a grid coordinate system, find out what the orientation needs to be , and then the coordinates of the goal
fn find_coordinates<'a>(grid_coords: &HashMap<&'a str, (u64, u64)>, known_coordinates: &HashMap<&'a str, &Coor>, goal_node: &str) -> Option<Coor> {
    let (&anchor_id, &anchor_real) = known_coordinates.iter().next()?;
    let &(anchor_gx, anchor_gy) = grid_coords.get(anchor_id)?;

    let anchor_real_x = anchor_real.0 as i64;
    let anchor_real_y = anchor_real.1 as i64;
    let anchor_gx = anchor_gx as i64;
    let anchor_gy = anchor_gy as i64;

    // for each orientation, we check if the known coordinates overlap. If so, we have our orientation, and we can find the coordinates of the desired node
    for orientation_idx in 0..8 {
        let mut matches_all = true;

        for (&node_id, &real_coor) in known_coordinates {
            let &(gx, gy) = grid_coords.get(node_id)?;
            let dx = gx as i64 - anchor_gx;
            let dy = gy as i64 - anchor_gy;

            let (tx, ty) = get_orientations(dx, dy)[orientation_idx];

            if (anchor_real_x + tx, anchor_real_y + ty)
                != (real_coor.0 as i64, real_coor.1 as i64)
            {
                matches_all = false;
                break;
            }
        }

        if matches_all {
            let &(ggx, ggy) = grid_coords.get(goal_node)?;
            let gdx = ggx as i64 - anchor_gx;
            let gdy = ggy as i64 - anchor_gy;
            let (gtx, gty) = get_orientations(gdx, gdy)[orientation_idx];

            let final_x = i32::try_from(anchor_real_x + gtx).ok()?;
            let final_y = i32::try_from(anchor_real_y + gty).ok()?;
            return Some(Coor(final_x, final_y));
        }
    }

    None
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
