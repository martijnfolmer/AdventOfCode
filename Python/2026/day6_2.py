import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


def solve_puzzle(_input_list: list):

    # create a node graph
    node_graph = create_node_graph(_input_list)

    return 0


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
    sample_solution = solve_puzzle(sample_list)
    print(f"Output : {sample_solution}, Solution = {solution_sample1}, Valid = {sample_solution == solution_sample1}, "
          f"it took {round((time.time() - start_time)*1000)} ms")

    # The actual puzzle
    start_time = time.time()
    input_path = parent_path / "Puzzles" / "2026" / day / "Input.txt"
    input_list = read_lines(input_path)
    input_solution = solve_puzzle(input_list)
    print(f"Output : {input_solution}, Solution = {solution_input}, Valid = {input_solution == solution_input}, "
          f"it took {round((time.time() - start_time)*1000)} ms")


if __name__ == "__main__":
    run()
