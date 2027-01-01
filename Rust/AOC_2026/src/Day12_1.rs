use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::env;
use std::path::{Path, PathBuf};
use std::time::Instant;

use helpers::read_and_write::read_txt_file_to_vec;

pub fn run() {
    let start = Instant::now();

    let current_day: &str = "Day12";
    let part: &str = "1";
    let solution_sample: u64 = 19472200;
    let solution_input: u64 = 797942033276968;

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
    let sol = solve_puzzle(&_input_sample, 9);
    println!(
        "Solution to sample : {}, real solution {}, valid {}",
        sol,
        solution_sample,
        sol == solution_sample
    );

    // input solution
    let _input_puzzle1: Vec<String> = read_txt_file_to_vec(input_path_str);
    let sol = solve_puzzle(&_input_puzzle1, 9);
    println!(
        "Solution to puzzle : {}, real solution {}, valid {}",
        sol,
        solution_input,
        sol == solution_input
    );

    let duration_puzzle = start.elapsed();
    println!("Total execution time of this part: {:?}", duration_puzzle);
}

/// We are using a recursive solution, where we calculated the paths of the rooms first, before we expand them
fn solve_puzzle(data: &Vec<String>, num_recursive_expansions: usize) -> u64 {
    let mut mundane: HashMap<char, Vec<Vec<char>>> = HashMap::new();
    let mut recursive: HashMap<char, Vec<Vec<char>>> = HashMap::new();
    let mut cur_grid: Vec<Vec<char>> = Vec::new();
    let mut cur_name: char = 'N';

    // Parse input into recursive and mundane maps
    for line in data {
        if line.contains("Room") {
            let parts: Vec<&str> = line.split(' ').collect();
            cur_name = parts.get(1).unwrap().chars().nth(1).unwrap();
            continue;
        }
        if !line.is_empty() {
            cur_grid.push(line.chars().collect());
        } else if !cur_grid.is_empty() {
            if mundane.len() == recursive.len() {
                recursive.insert(cur_name, cur_grid);
            } else {
                mundane.insert(cur_name, cur_grid);
            }
            cur_grid = Vec::new();
        }
    }
    if !cur_grid.is_empty() {
        mundane.insert(cur_name, cur_grid);
    }

    // Build depth-0 Room summaries from the mundane grids
    let mut current: HashMap<char, Room> = recursive
        .into_iter()
        .map(|(id, rec_grid)| {
            let mun_grid = mundane.get(&id).expect("Matching mundane grid for room");
            (id, Room::new(mun_grid, rec_grid))
        })
        .collect();

    // Iteratively compress each fractal level bottom-up
    for _ in 0..num_recursive_expansions {
        current = current
            .iter()
            .map(|(&id, room)| (id, room.recurse(&current)))
            .collect();
    }

    // Shortest path from Left to Right (or Right to Left, which is symmetric) in Room 'T'
    current
        .get(&'T')
        .expect("To find room T")
        .cost_rl
        .expect("To find a solution")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

struct Room {
    recursive: Vec<Vec<char>>,
    cost_tr: Option<u64>,
    cost_tb: Option<u64>,
    cost_tl: Option<u64>,
    cost_rb: Option<u64>,
    cost_rl: Option<u64>,
    cost_bl: Option<u64>,
}

impl Room {
    /// Base case (depth 0): computes the 6 edge-to-edge shortest paths across the mundane grid
    /// because each room has 4 entrances/exits, so it there are 6 possible combinations between
    /// edges

    // Initialize the room
    fn new(mundane: &[Vec<char>], recursive: Vec<Vec<char>>) -> Self {
        let h = mundane.len();
        let w = mundane[0].len();

        // Helper BFS on the mundane grid (where '.' empty and passable, '#' is wall)
        let cost_grid = |start: (usize, usize)| -> Vec<Vec<Option<u64>>> {
            let mut distances = vec![vec![None; w]; h];
            let mut queue = VecDeque::new();

            distances[start.1][start.0] = Some(0);
            queue.push_back((start, 0u64));

            while let Some(((x, y), cost)) = queue.pop_front() {
                let neighbors = [
                    y.checked_sub(1).map(|ny| (x, ny)),
                    (y + 1 < h).then_some((x, y + 1)),
                    x.checked_sub(1).map(|nx| (nx, y)),
                    (x + 1 < w).then_some((x + 1, y)),
                ];

                for (nx, ny) in neighbors.into_iter().flatten() {
                    if mundane[ny][nx] != '#' && distances[ny][nx].is_none() {
                        distances[ny][nx] = Some(cost + 1);
                        queue.push_back(((nx, ny), cost + 1));
                    }
                }
            }
            distances
        };

        // Locate the opening ('.') on each of the four outer borders, should be in the middle,
        // so rooms can be put next to eachother, but you never know. (also, we assume there
        let top = (0..w)
            .map(|x| (x, 0))
            .find(|&(x, y)| mundane[y][x] == '.');
        let right = (0..h)
            .map(|y| (w - 1, y))
            .find(|&(x, y)| mundane[y][x] == '.');
        let bottom = (0..w)
            .map(|x| (x, h - 1))
            .find(|&(x, y)| mundane[y][x] == '.');
        let left = (0..h)
            .map(|y| (0, y))
            .find(|&(x, y)| mundane[y][x] == '.');

        let costs_from_top = cost_grid(top.unwrap());
        let costs_from_right = cost_grid(right.unwrap());
        let costs_from_bottom = cost_grid(bottom.unwrap());

        // Costs between top, left, right and bottom
        Self {
            recursive,
            cost_tr: costs_from_top[right.unwrap().1][right.unwrap().0],
            cost_tb: costs_from_top[bottom.unwrap().1][bottom.unwrap().0],
            cost_tl: costs_from_top[left.unwrap().1][left.unwrap().0],
            cost_rb: costs_from_right[bottom.unwrap().1][bottom.unwrap().0],
            cost_rl: costs_from_right[left.unwrap().1][left.unwrap().0],
            cost_bl: costs_from_bottom[left.unwrap().1][left.unwrap().0],
        }
    }

    /// Dijkstra shortest-path across sub-rooms using the previous depth's precomputed costs.
    fn rec_distances(
        &self,
        starts: impl IntoIterator<Item = (((usize, usize), Side), u64)>,
        others: &HashMap<char, Self>,
    ) -> HashMap<((usize, usize), Side), u64> {
        let h = self.recursive.len();
        let w = self.recursive[0].len();

        let mut distances: HashMap<((usize, usize), Side), u64> = HashMap::new();
        let mut heap: BinaryHeap<Reverse<(u64, (usize, usize), Side)>> = BinaryHeap::new();

        for ((pos, side), cost) in starts {
            distances.insert((pos, side), cost);
            heap.push(Reverse((cost, pos, side)));
        }

        while let Some(Reverse((cost, (x, y), side))) = heap.pop() {
            if distances
                .get(&((x, y), side))
                .is_some_and(|&best| cost > best)
            {
                continue;
            }

            let room_id = self.recursive[y][x];
            let Some(r) = others.get(&room_id) else {
                continue;
            };

            // Step across the outer wall into the adjacent sub-room
            let external = match side {
                Side::Top => y.checked_sub(1).map(|ny| ((x, ny), Side::Bottom)),
                Side::Right => (x + 1 < w).then_some(((x + 1, y), Side::Left)),
                Side::Bottom => (y + 1 < h).then_some(((x, y + 1), Side::Top)),
                Side::Left => x.checked_sub(1).map(|nx| ((nx, y), Side::Right)),
            };

            if let Some((next_pos, next_side)) = external {
                let next_cost = cost + 1;
                if distances
                    .get(&(next_pos, next_side))
                    .is_none_or(|&best| next_cost < best)
                {
                    distances.insert((next_pos, next_side), next_cost);
                    heap.push(Reverse((next_cost, next_pos, next_side)));
                }
            }

            //Traverse internally through the current sub-room to its other 3 sides
            let internal = match side {
                Side::Top => [
                    (Side::Left, r.cost_tl),
                    (Side::Bottom, r.cost_tb),
                    (Side::Right, r.cost_tr),
                ],
                Side::Right => [
                    (Side::Top, r.cost_tr),
                    (Side::Left, r.cost_rl),
                    (Side::Bottom, r.cost_rb),
                ],
                Side::Bottom => [
                    (Side::Left, r.cost_bl),
                    (Side::Top, r.cost_tb),
                    (Side::Right, r.cost_rb),
                ],
                Side::Left => [
                    (Side::Top, r.cost_tl),
                    (Side::Right, r.cost_rl),
                    (Side::Bottom, r.cost_bl),
                ],
            };

            for (next_side, internal_cost) in internal {
                if let Some(c) = internal_cost {
                    let next_cost = cost + c;
                    if distances
                        .get(&((x, y), next_side))
                        .is_none_or(|&best| next_cost < best)
                    {
                        distances.insert(((x, y), next_side), next_cost);
                        heap.push(Reverse((next_cost, (x, y), next_side)));
                    }
                }
            }
        }

        distances
    }

    /// Computes the 6 edge-to-edge costs for this room at depth N from depth N-1
    fn recurse(&self, others: &HashMap<char, Self>) -> Self {
        let h = self.recursive.len();
        let w = self.recursive[0].len();

        let costs_from_top = self.rec_distances((0..w).map(|x| (((x, 0), Side::Top), 0)), others);
        let costs_from_right =
            self.rec_distances((0..h).map(|y| (((w - 1, y), Side::Right), 0)), others);
        let costs_from_bottom =
            self.rec_distances((0..w).map(|x| (((x, h - 1), Side::Bottom), 0)), others);

        Self {
            recursive: self.recursive.clone(),
            cost_tr: (0..h)
                .filter_map(|y| costs_from_top.get(&((w - 1, y), Side::Right)).copied())
                .min(),
            cost_tb: (0..w)
                .filter_map(|x| costs_from_top.get(&((x, h - 1), Side::Bottom)).copied())
                .min(),
            cost_tl: (0..h)
                .filter_map(|y| costs_from_top.get(&((0, y), Side::Left)).copied())
                .min(),
            cost_rb: (0..w)
                .filter_map(|x| costs_from_right.get(&((x, h - 1), Side::Bottom)).copied())
                .min(),
            cost_rl: (0..h)
                .filter_map(|y| costs_from_right.get(&((0, y), Side::Left)).copied())
                .min(),
            cost_bl: (0..h)
                .filter_map(|y| costs_from_bottom.get(&((0, y), Side::Left)).copied())
                .min(),
        }
    }
}
