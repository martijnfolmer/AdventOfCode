import sys
import time
import numpy as np
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


def solve_puzzle(_input_list: list):

    # Count each of the values
    counter_dict = {}
    for number in _input_list:
        counter_dict[number] = counter_dict.get(number, 0) + 1  # 0 becomes default when number is not in counter_dict

    # Sort the dictionary based on its number of occurences (reverse = false to get least common first)
    sorted_dict = sorted(counter_dict.items(), key=lambda x: x[1], reverse=False)

    # multiply each entry in the most common list
    tot_val = np.prod([int(val[0]) for val in sorted_dict[:3]])

    return tot_val


def run():

    day = "Day1"
    part = "2"
    solution_sample1 = 193050
    solution_input = 102181716

    parentPath = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    # The example sample
    start_time = time.time()
    samplePath = parentPath / "Puzzles" / "2026" / day / "Sample1.txt"
    sample_list = read_lines(samplePath)
    sample_solution = solve_puzzle(sample_list)
    print(f"Output : {sample_solution}, Solution = {solution_sample1}, Valid = {sample_solution == solution_sample1}, "
          f"it took {round((time.time() - start_time)*1000)} ms")

    # The actual puzzle
    start_time = time.time()
    inputPath = parentPath / "Puzzles" / "2026" / day / "Input.txt"
    input_list = read_lines(inputPath)
    input_solution = solve_puzzle(input_list)
    print(f"Output : {input_solution}, Solution = {solution_input}, Valid = {input_solution == solution_input}, "
          f"it took {round((time.time() - start_time)*1000)} ms")


if __name__ == "__main__":
    run()
