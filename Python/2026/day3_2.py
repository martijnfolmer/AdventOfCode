import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
import Helpers.AdventOfCode.standard as std

"""
    Running at about 95 ms, that nested for loop is a lot, but can we do something about it?
"""


def solve_puzzle(_input_list: list):

    grid = [[cur_char for cur_char in line] for line in _input_list]

    num_squares = 0
    all_coor = std.grid_get_all_loc_of_val(grid, ["#"])  # find all the coordinates
    coor_set = set([(coor[1], coor[2]) for coor in all_coor])

    for idx, coor_top_left in enumerate(all_coor[:-1]):
        for coor_top_right in all_coor[idx+1:]:
            diffx = coor_top_right[1] - coor_top_left[1]
            diffy = coor_top_right[2] - coor_top_left[2]

            if diffx <= 0 or diffy < 0:
                continue

            # Are the calculated bottom right and bottom left coordinates in the set with all the
            if (coor_top_left[1] + diffy, coor_top_left[2] - diffx) in coor_set and (coor_top_right[1] + diffy, coor_top_right[2] - diffx) in coor_set:
                num_squares += 1

    return num_squares


def run():

    day = "Day3"
    part = "2"
    solution_sample1 = 196
    solution_input = 1929

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    # The example sample
    start_time = time.time()
    sample_path = parent_path / "Puzzles" / "2026" / day / "Sample2.txt"
    sample_list = std.read_lines(sample_path)
    sample_solution = solve_puzzle(sample_list)
    print(f"Output : {sample_solution}, Solution = {solution_sample1}, Valid = {sample_solution == solution_sample1}, "
          f"it took {round((time.time() - start_time)*1000)} ms")

    # The actual puzzle
    start_time = time.time()
    input_path = parent_path / "Puzzles" / "2026" / day / "Input.txt"
    input_list = std.read_lines(input_path)
    input_solution = solve_puzzle(input_list)
    print(f"Output : {input_solution}, Solution = {solution_input}, Valid = {input_solution == solution_input}, "
          f"it took {round((time.time() - start_time)*1000)} ms")


if __name__ == "__main__":
    run()
