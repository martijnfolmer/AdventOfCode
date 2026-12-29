import sys
import time
import math
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


def solve_puzzle(_input_list: list, _add : int):
    initial = _input_list[0].split(' ')[1]

    password_start = int(_input_list[1].split(' ')[2]) + _add
    password_length = int(_input_list[2].split(' ')[2])

    l0 = len(initial)
    start_idx = password_start - 1

    result = []
    for idx in range(start_idx, start_idx + password_length):
        while idx >= l0:
            rem = idx - l0
            k = (math.isqrt(8 * rem + 1) - 1) // 2
            block_start = l0 + k * (k + 1) // 2
            d = idx - block_start
            idx = 2 * k - d
        result.append(initial[idx])

    return "".join(result)

def run():

    day = "Day8"
    part = "2"
    solution_sample1 = "edebcaac"
    solution_input = "vbtjwbpnjcjwbpnv"

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    # The example sample
    start_time = time.time()
    sample_path = parent_path / "Puzzles" / "2026" / day / "Sample1.txt"
    sample_list = read_lines(sample_path)
    sample_solution = solve_puzzle(sample_list, 100000000000000)
    print(f"Output : {sample_solution}, Solution = {solution_sample1}, Valid = {sample_solution == solution_sample1}, "
          f"it took {round((time.time() - start_time)*1000)} ms")

    # The actual puzzle
    start_time = time.time()
    input_path = parent_path / "Puzzles" / "2026" / day / "Input.txt"
    input_list = read_lines(input_path)
    input_solution = solve_puzzle(input_list, 100000000000000)
    print(f"Output : {input_solution}, Solution = {solution_input}, Valid = {input_solution == solution_input}, "
          f"it took {round((time.time() - start_time)*1000)} ms")


if __name__ == "__main__":
    run()
