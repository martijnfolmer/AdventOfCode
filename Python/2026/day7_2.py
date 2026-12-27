import time
from pathlib import Path
from z3 import *

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


# So this, this is just a Z3 puzzle. Linear equations solver, lets gooooooooooo.
# Todo : linear equation solver myself?

def solve_puzzle(_input_list: list):
    s = Solver()

    points = {}  # what contains our symbolic references for the solver
    for line in _input_list:
        parts = line.split(" ")
        if 'at' in line:
            node = parts[0]
            points = add_node_name(node, points)
            px, py = points[node]
            coor_x = int(parts[3].split(",")[0])
            coor_y = int(parts[3].split(",")[1])
            s.add(px == coor_x, py == coor_y)
        elif 'from' in line:
            node_from = parts[-1]
            points = add_node_name(node_from, points)
            node = parts[0]
            points = add_node_name(node, points)

            px1, py1 = points[node]
            px2, py2 = points[node_from]
            coor_x_diff = int(parts[2].split(",")[0])
            coor_y_diff = int(parts[2].split(",")[1])

            s.add(px1 == px2 + coor_x_diff, py1 == py2 + coor_y_diff)
        else:
            node = parts[0]
            node_1 = parts[3]
            node_2 = parts[5]
            points = add_node_name(node, points)
            points = add_node_name(node_1, points)
            points = add_node_name(node_2, points)

            px1, py1 = points[node]
            px2, py2 = points[node_1]
            px3, py3 = points[node_2]

            s.add(px1 == (px2 + px3) / 2, py1 == (py2 + py3) / 2)

    if s.check() == sat:
        m = s.model()
        x, y = points['X']
        return f"{m[x].as_decimal(2)},{m[y].as_decimal(2)}"
    return ""


def add_node_name(_node: str, _points: dict):
    if _node not in _points.keys():
        _points[_node] = (Real(f"{_node}_x"), Real(f"{_node}_y"))
    return _points


def run():
    day = "Day7"
    part = "2"
    solution_input = "14464,16258"

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    # The actual puzzle
    start_time = time.time()
    input_path = parent_path / "Puzzles" / "2026" / day / "Input.txt"
    input_list = read_lines(input_path)
    input_solution = solve_puzzle(input_list)
    print(f"Output : {input_solution}, Solution = {solution_input}, Valid = {input_solution == solution_input}, "
          f"it took {round((time.time() - start_time) * 1000)} ms")


if __name__ == "__main__":
    run()
