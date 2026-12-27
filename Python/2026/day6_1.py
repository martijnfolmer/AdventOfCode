import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines, BFS_node_graph, edge_distance_node_graph


def solve_puzzle(_input_list: list) -> int:
    # create a node graph
    node_graph = create_node_graph(_input_list)

    # find all the corners
    all_corners = [key for (key, value) in zip(node_graph.keys(), node_graph.values()) if len(value) == 2]

    # for each corner, find all the distances
    corner_distances = [edge_distance_node_graph(node_graph, corner) for corner in all_corners]

    # find the maximum distance to any corner, the center node should have the smallest maximum distance
    max_dist_to_corner = {
        node: max(dists[node] for dists in corner_distances)
        for node in node_graph
    }

    minimum_distance = min(max_dist_to_corner.values())
    keys = [key for key, val in max_dist_to_corner.items() if val == minimum_distance]

    return int(keys[0])


def create_node_graph(_input: list) -> dict:
    all_nodes = {}

    for line in _input:
        line = line.strip()
        if not line or "-" not in line:
            continue

        left, right_part = line.split("-", 1)
        left = left.strip()
        right = [node.strip() for node in right_part.split(",") if node.strip()]

        # one way direction
        all_nodes.setdefault(left, set()).update(right)

        # other way direction
        for connection in right:
            all_nodes.setdefault(connection, set()).add(left)

    return {node: list(neighbors) for node, neighbors in all_nodes.items()}  # back to list


def run():
    day = "Day6"
    part = "1"
    solution_sample1 = 6
    solution_input = 256

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    # The example sample
    start_time = time.time()
    sample_path = parent_path / "Puzzles" / "2026" / day / "Sample1.txt"
    sample_list = read_lines(sample_path)
    sample_solution = solve_puzzle(sample_list)
    print(f"Output : {sample_solution}, Solution = {solution_sample1}, Valid = {sample_solution == solution_sample1}, "
          f"it took {round((time.time() - start_time) * 1000)} ms")

    # The actual puzzle
    start_time = time.time()
    input_path = parent_path / "Puzzles" / "2026" / day / "Input.txt"
    input_list = read_lines(input_path)
    input_solution = solve_puzzle(input_list)
    print(f"Output : {input_solution}, Solution = {solution_input}, Valid = {input_solution == solution_input}, "
          f"it took {round((time.time() - start_time) * 1000)} ms")


if __name__ == "__main__":
    run()
