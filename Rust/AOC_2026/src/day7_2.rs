use std::path::{Path, PathBuf};
use std::env;
use std::time::Instant;
use std::collections::HashMap;


use helpers::read_and_write::read_txt_file_to_vec;


pub fn run(){
    let start = Instant::now();

    let current_day: &str = "Day7";
    let part: &str = "2";
    let solution_input : &str = "14464,16258";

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


    // Convert PathBuf -> &str
    let input_path_str: &str = input_path.to_str().expect("Invalid UTF-8 path");

    println!("\nWorking on {}, part {}", current_day, part);

    // input solution
    let _input_puzzle1: Vec<String> = read_txt_file_to_vec(input_path_str);
    let sol = solve_puzzle(&_input_puzzle1);
    println!("Solution to puzzle : {}, real solution {}, valid {}", sol, solution_input, sol == solution_input);

    let duration_puzzle = start.elapsed();
    println!("Total execution time of this part: {:?}", duration_puzzle);

}

/// Linear equation solver using a joint augmented matrix, with gauss-jordan elimination
/// Essentially, we can pass token values and we pass the location at the RHS of the matrix
/// - t is at (x,y)-> t=(x,y) -> (t, 1.0), RHS, (x, y)
/// - t is dx, dy away from s -> t-s = (dx,dy) -> (t, 1.0), (s, -1.0), RHS (dx, dy)
/// - t is between p1 and p2 -> 2t-p1 -p2 = (0, 0) -> (t, 2.0), (p1, -1.0), (p2, -1.0), RHS (0, 0)
/// (for more difficult things, use Z3)
fn solve_puzzle(data : &Vec<String>) -> String{

    let mut name_to_idx: HashMap<&str, usize> = HashMap::new();
    let mut get_idx = |name| -> usize {
        let next_id = name_to_idx.len();
        *name_to_idx.entry(name).or_insert(next_id)
    };

    let mut equations: Vec<(Vec<(usize, f64)>, f64, f64)> = Vec::new();

    // When we parse the equations, we can pass token values on the left hand side and we pass the location at the RHS of the matrix
    // - t is at (x,y)-> t=(x,y) -> (t, 1.0), RHS, (x, y)
    // - t is dx, dy away from s -> t-s = (dx,dy) -> (t, 1.0), (s, -1.0), RHS (dx, dy)
    // - t is between p1 and p2 -> 2t-p1 -p2 = (0, 0) -> (t, 2.0), (p1, -1.0), (p2, -1.0), RHS (0, 0)
    for line in data {
        let parts: Vec<&str> = line.split(' ').collect();

        if parts.contains(&"at") {
            let t = get_idx(parts[0]);
            let coords: Vec<f64> = parts[3].split(',').map(|s| s.parse().unwrap()).collect();
            equations.push((vec![(t, 1.0)], coords[0], coords[1]));
        }
        else if parts.contains(&"from") {
            let t = get_idx(parts[0]);
            let s = get_idx(parts[4]);
            let offsets: Vec<f64> = parts[2].split(',').map(|s| s.parse().unwrap()).collect();
            equations.push((vec![(t, 1.0), (s, -1.0)], offsets[0], offsets[1]));
        }
        else if parts.contains(&"between") {
            let t = get_idx(parts[0]);
            let p1 = get_idx(parts[3]);
            let p2 = get_idx(parts[5]);
            equations.push((vec![(t, 2.0), (p1, -1.0), (p2, -1.0)], 0.0, 0.0));
        }
    }

    // We turn this list of equations into a joint augmented matrix, which has dimensions num_equations * (num_variables + 2)
    let num_vars = name_to_idx.len();
    let num_eqs = equations.len();

    let mut mat = vec![vec![0.0_f64; num_vars + 2]; num_eqs];
    for (row, (terms, rx, ry)) in equations.into_iter().enumerate() {
        for (col, coeff) in terms {
            mat[row][col] += coeff;
        }
        mat[row][num_vars] = rx;
        mat[row][num_vars + 1] = ry;
    }

    // Gauss-jordan elimination to find variables we can solve
    let mut pivot_row = 0;
    let mut col_to_pivot_row = vec![None; num_vars];

    for col in 0..num_vars {
        if pivot_row >= num_eqs {
            break;
        }

        let mut max_row = pivot_row;
        for r in (pivot_row + 1)..num_eqs {
            if mat[r][col].abs() > mat[max_row][col].abs() {
                max_row = r;
            }
        }

        if mat[max_row][col].abs() < 1e-9 {
            continue;
        }

        mat.swap(pivot_row, max_row);
        col_to_pivot_row[col] = Some(pivot_row);

        let pivot_val = mat[pivot_row][col];
        for c in col..(num_vars + 2) {
            mat[pivot_row][c] /= pivot_val;
        }

        for r in 0..num_eqs {
            if r != pivot_row && mat[r][col].abs() > 1e-9 {
                let factor = mat[r][col];
                for c in col..(num_vars + 2) {
                    mat[r][c] -= factor * mat[pivot_row][c];
                }
            }
        }

        pivot_row += 1;
    }

    // then we extract X, which is where the shovel is buried
    let x_idx = name_to_idx["X"];
    let row = col_to_pivot_row[x_idx].expect("Variable X has no unique solution!");

    let ans_x = mat[row][num_vars].round() as i64;
    let ans_y = mat[row][num_vars + 1].round() as i64;

    format!("{},{}", ans_x, ans_y)
}