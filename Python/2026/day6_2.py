import sys
import time

from collections import deque
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines, edge_distance_node_graph, node_graph_to_grid_coordinates


def solve_puzzle(_input_list: list, _coor: list, goal_node):
    # known coordinates
    know_coor = {
        "1": _coor[0],
        "2": _coor[1],
        "3": _coor[2],
    }

    # create a node graph
    node_graph = create_node_graph(_input_list)

    # Create a grid coordinate system
    all_coordinates = node_graph_to_grid_coordinates(node_graph)

    # triangulation using the three known points, and mirror + rotation the grid
    goal_coordinate = find_coordinates(all_coordinates, know_coor, goal_node)

    return goal_coordinate


def find_coordinates(grid_coords: dict, known_coordinates: dict, goal_node):
    """
        grid_coords: {node_id: (x, y)} from your 2-corner BFS coordinate system
        known_coordinates: {node_id: (real_x, real_y)} for at least 3 triangulation nodes
        goal_node: the node_id whose real coordinates we want
    """

    # first node is the anchor point, from which each we try
    anchor_id, (anchor_real_x, anchor_real_y) = next(iter(known_coordinates.items()))
    anchor_my_x, anchor_my_y = grid_coords[anchor_id]

    # Try all 8 rotations/reflections, and check if this is the orientation that matches the triangulation odes
    for orientation_idx in range(8):
        matches_all = True
        for node_id, (real_x, real_y) in known_coordinates.items():
            # Vector relative to anchor in our temporary grid
            dx = grid_coords[node_id][0] - anchor_my_x
            dy = grid_coords[node_id][1] - anchor_my_y

            # Rotate/mirror that vector
            tx, ty = get_orientations(dx, dy)[orientation_idx]

            # Check if it lands on the real coordinate, if not, we try the next orientation
            if (anchor_real_x + tx, anchor_real_y + ty) != (real_x, real_y):
                matches_all = False
                break

        # all triangulation nodes work, so we find the desired goal coordinate
        if matches_all:
            gdx = grid_coords[goal_node][0] - anchor_my_x
            gdy = grid_coords[goal_node][1] - anchor_my_y
            gtx, gty = get_orientations(gdx, gdy)[orientation_idx]
            return f"{anchor_real_x + gtx},{anchor_real_y + gty}"

    return None


# 4 rotations x 2 mirror flips, showing all orientations of the grids
def get_orientations(x, y):
    return [
        (x, y), (-x, y), (x, -y), (-x, -y),
        (y, x), (-y, x), (y, -x), (-y, -x),
    ]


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
    part = "2"
    solution_sample1 = "12,22"
    solution_input = "36,57"

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    # The example sample
    start_time = time.time()
    sample_path = parent_path / "Puzzles" / "2026" / day / "Sample1.txt"
    sample_list = read_lines(sample_path)
    sample_solution = solve_puzzle(sample_list, [[11, 20], [10, 22], [12, 20]], "7")
    print(f"Output : {sample_solution}, Solution = {solution_sample1}, Valid = {sample_solution == solution_sample1}, "
          f"it took {round((time.time() - start_time) * 1000)} ms")

    # The actual puzzle
    start_time = time.time()
    input_path = parent_path / "Puzzles" / "2026" / day / "Input.txt"
    input_list = read_lines(input_path)
    input_solution = solve_puzzle(input_list, [[47, 30], [29, 59], [56, 35]], "2026")
    print(f"Output : {input_solution}, Solution = {solution_input}, Valid = {input_solution == solution_input}, "
          f"it took {round((time.time() - start_time) * 1000)} ms")


if __name__ == "__main__":
    run()
