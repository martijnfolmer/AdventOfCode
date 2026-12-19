import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


def solve_puzzle(_input_list: list):

    six = "roygbv"  # repeating pattern
    pos = 0         # position
    program = _input_list[0] # the input of sample

    for char in program:
        while True:
            pos += 1
            char_from_size = six[pos % 6]
            if char_from_size == char:
                break
    return pos


def run():

    day = "Day2"
    part = "1"

    solution_input = 3716

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    all_sample_solutions = [16, 11, 30, 35] # 4 samples, with the following answers

    # The example sample
    for idx in range(len(all_sample_solutions)):
        start_time = time.time()
        sample_path = parent_path / "Puzzles" / "2026" / day / f"Sample{idx+1}.txt"
        sample_list = read_lines(sample_path)
        sample_solution = solve_puzzle(sample_list)
        solution_sample = all_sample_solutions[idx]
        print(f"Output : {sample_solution}, Solution = {solution_sample}, Valid = {sample_solution == solution_sample}, "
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
