import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


def solve_puzzle(_input_list: list):
    all_loc = {}  # index and location
    seen = set()

    while 'SHOVEL' not in all_loc.keys():
        for line in _input_list:
            parts = line.split(" ")

            if parts[0] in seen:
                continue

            if 'at' in line:
                node = parts[0]
                coor_x = int(parts[3].split(",")[0])
                coor_y = int(parts[3].split(",")[1])
                all_loc[node] = [coor_x, coor_y]
                seen.add(node)
            elif 'from' in line:
                node_from = parts[-1]
                node = parts[0]
                if node_from in all_loc.keys():
                    coor_x_diff = int(parts[2].split(",")[0])
                    coor_y_diff = int(parts[2].split(",")[1])
                    all_loc[node] = [all_loc[node_from][0] + coor_x_diff, all_loc[node_from][1] + coor_y_diff]
                    seen.add(node)
            else:
                node = parts[0]
                node_1 = parts[3]
                node_2 = parts[5]
                if node_1 in all_loc.keys() and node_2 in all_loc.keys():
                    coor_x = (all_loc[node_1][0] + all_loc[node_2][0]) // 2
                    coor_y = (all_loc[node_1][1] + all_loc[node_2][1]) // 2
                    all_loc[node] = [coor_x, coor_y]
                    seen.add(node)

    return f"{all_loc['SHOVEL'][0]},{all_loc['SHOVEL'][1]}"


def run():
    day = "Day7"
    part = "1"
    solution_sample1 = "10185,13797"
    solution_input = "10599,11485"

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
          f"it took {round((time.time() - start_time)*1000)} ms")


if __name__ == "__main__":
    run()
