import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
import Helpers.AdventOfCode.standard as std


def solve_puzzle(_input_list: list):

    grid = [[cur_char for cur_char in line] for line in _input_list]
    width, height = len(grid[0]), len(grid)

    num_squares = 0
    for yco, line in enumerate(grid):
        all_coor = std.array_get_all_val_and_loc(line, ['#'])
        if len(all_coor)>1:
            for idx, coor_left in enumerate(all_coor[:-1]):
                for coor_right in all_coor[idx+1:]:
                    side_length = coor_right[1] - coor_left[1]
                    if yco + side_length<height and grid[yco + side_length][coor_left[1]] == "#" and grid[yco + side_length][coor_right[1]] == "#":
                        num_squares += 1

    return num_squares




def run():

    day = "Day3"
    part = "1"
    solution_sample1 = 2
    solution_input = 402

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    # The example sample
    start_time = time.time()
    sample_path = parent_path / "Puzzles" / "2026" / day / "Sample1.txt"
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
