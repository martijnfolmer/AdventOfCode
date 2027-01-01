use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::env;
use std::hash::{BuildHasherDefault, Hasher};
use std::path::{Path, PathBuf};
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;

pub fn run() {
    let start = Instant::now();

    let current_day: &str = "Day10";
    let part: &str = "2";
    let solution_sample: i64 = 21 * 16 * 34;
    let solution_input: i64 = 1061886400;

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

const MAX_ROBOTS: usize = 16;

// Normal Hashmap uses SipHash, which is strong against attacks, but relatively slow
// FxHasher trades cryptographic hardening for speed, it mixes 8-bytes chunks
// the seed is always 0 and the algorithm is deterministic, an attacker could take advantage of that
// so don't do this unless your
#[derive(Default)]
struct FxHasher {
    hash: usize,
}

// Create the faster hashmap, each hash requires a new instance of hasher
type FastHashMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        // returns the finalized u64-bit hash value requested by hashmap after write calls finish
        self.hash as u64
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        // write action of the hash, when we add new bytes
        const K: usize = 0x517cc1b727220a95; // An odd 64-bit mixing constant, this will not compile on 32-bit platforms
        let mut hash = self.hash;
        for chunk in bytes.chunks(8) {
            // process 8 bytes at a time
            let mut word = 0usize;
            for (i, &b) in chunk.iter().enumerate() {
                word |= (b as usize) << (i * 8);
            }
            hash = (hash.rotate_left(5) ^ word).wrapping_mul(K);
        }
        self.hash = hash;
    }
}

fn solve_puzzle(data: &Vec<String>) -> i64 {
    let mut all_grids: Vec<Vec<Vec<char>>> = Vec::new();
    let mut cur_grid: Vec<Vec<char>> = Vec::new();

    // Turn input into grids we can perform pathfinding on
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

    let mut total_distance: i64 = 1;

    for grid in all_grids {
        let height = grid.len();
        let width = grid[0].len();
        let size = width * height;
        assert!(size <= u16::MAX as usize, "Grid exceeds 65,535 cells"); // this doesn't happen for our stuff

        let mut is_wall = vec![false; size];
        let mut is_shelter = vec![false; size];
        let mut shelters: Vec<u16> = Vec::new();
        let mut initial_robots: Vec<u16> = Vec::new();

        // loop through the grid, and set all important locations to
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                match grid[y][x] {
                    '#' => is_wall[idx] = true,
                    'S' => {
                        is_shelter[idx] = true;
                        shelters.push(idx as u16);
                    }
                    '@' => initial_robots.push(idx as u16),
                    _ => {}
                }
            }
        }

        let num_robots = initial_robots.len();
        assert!(
            num_robots <= MAX_ROBOTS,
            "Increase MAX_ROBOTS to {}",
            num_robots
        );

        // Precompute next_cell[dir][cell]
        let dirs: [(i32, i32); 4] = [(1, 0), (0, -1), (-1, 0), (0, 1)];
        let mut next_cell = vec![vec![0u16; size]; 4];

        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                if is_wall[idx] {
                    continue;
                }
                for (d, &(dx, dy)) in dirs.iter().enumerate() {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && nx < width as i32 && ny >= 0 && ny < height as i32 {
                        let nidx = (ny as usize) * width + (nx as usize);
                        next_cell[d][idx] = if is_wall[nidx] {
                            idx as u16
                        } else {
                            nidx as u16
                        };
                    } else {
                        next_cell[d][idx] = idx as u16;
                    }
                }
            }
        }

        // Multi-source backwards BFS from ALL shelters to get exact shortest maze distance
        // from every cell to its nearest shelter
        let mut dist_to_shelter = vec![u16::MAX; size];
        let mut bfs_q: VecDeque<u16> = VecDeque::new();
        for &s in &shelters {
            dist_to_shelter[s as usize] = 0;
            bfs_q.push_back(s);
        }
        while let Some(cell) = bfs_q.pop_front() {
            let d = dist_to_shelter[cell as usize];
            for dir in 0..4 {
                let neighbor = next_cell[dir][cell as usize];
                if dist_to_shelter[neighbor as usize] == u16::MAX {
                    dist_to_shelter[neighbor as usize] = d + 1;
                    bfs_q.push_back(neighbor);
                }
            }
        }

        let heuristic = |robots: &[u16; MAX_ROBOTS]| -> u16 {
            let mut max_d = 0u16;
            for i in 0..num_robots {
                let d = dist_to_shelter[robots[i] as usize];
                if d > max_d {
                    max_d = d;
                }
            }
            max_d
        };

        // A* Search
        initial_robots.sort_unstable();
        let mut start_state = [0u16; MAX_ROBOTS];
        start_state[..num_robots].copy_from_slice(&initial_robots);

        let mut best_g: FastHashMap<[u16; MAX_ROBOTS], u16> = FastHashMap::default();
        best_g.insert(start_state, 0);

        // Min-heap ordered by f = g + h, breaking ties by lowest h (closest to goal)
        let mut open_set: BinaryHeap<Reverse<(u16, u16, [u16; MAX_ROBOTS])>> = BinaryHeap::new();
        let h0 = heuristic(&start_state);
        open_set.push(Reverse((h0, h0, start_state)));

        let mut found_steps: Option<u16> = None;

        while let Some(Reverse((_f, _h, cur))) = open_set.pop() {
            let g = best_g[&cur];

            // Goal check: all robots are on shelters
            if cur[..num_robots]
                .iter()
                .all(|&pos| is_shelter[pos as usize])
            {
                found_steps = Some(g);
                break;
            }

            let next_g = g + 1;

            for d in 0..4 {
                let mut next = cur;
                let mut moved = true;

                while moved {
                    moved = false;
                    for i in 0..num_robots {
                        if next[i] != cur[i] {
                            continue;
                        }
                        let target = next_cell[d][cur[i] as usize];
                        if target != cur[i] && !next[..num_robots].contains(&target) {
                            next[i] = target;
                            moved = true;
                        }
                    }
                }

                next[..num_robots].sort_unstable();
                let h = heuristic(&next);

                let is_better = match best_g.get(&next) {
                    Some(&prev_g) => next_g < prev_g,
                    None => true,
                };

                if is_better {
                    best_g.insert(next, next_g);
                    open_set.push(Reverse((next_g + h, h, next)));
                }
            }
        }

        if let Some(min_steps) = found_steps {
            total_distance *= min_steps as i64;
        }
    }

    total_distance
}
