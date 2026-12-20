import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


def create_a_counter(_program):
    counter_dict = {}
    for number in _program:
        counter_dict[number] = counter_dict.get(number, 0) + 1
    return counter_dict


def solve_puzzle(_input_list: list):
    program = _input_list[0]  # the input of sample
    dist_travelled = 0

    six_dixt = {
        'r': 0,
        'o': 1,
        'y': 2,
        'g': 3,
        'b': 4,
        'v': 5
    }

    counter_dict = create_a_counter(program)
    # print(counter_dict)

    current_location = 'r'  # we always start in 'r', not necessarily the start of the program

    while len(counter_dict) > 0:

        # current distance travelled, any of the same type will advance distance travelled with 6
        dist_travelled += 6 * counter_dict[current_location]
        counter_dict.pop(current_location)
        if len(counter_dict) == 0:
            break

        # Find the next thing we need to go to (farthest away)
        max_dist = 0
        max_next_location = 'r'

        current_position = six_dixt[current_location]
        for instruction in counter_dict.keys():
            next_position = six_dixt[instruction]

            if next_position > current_position:
                if next_position - current_position > max_dist:
                    max_dist = next_position - current_position
                    max_next_location = instruction
            elif next_position < current_position:
                if 6 - current_position + next_position > max_dist:
                    max_dist = 6 - current_position + next_position
                    max_next_location = instruction

        # make the next location we go to
        dist_travelled += max_dist
        current_location = max_next_location
        counter_dict[current_location] -= 1  # we have already travelled there, so we remove it
    return dist_travelled


def run():
    day = "Day2"
    part = "2"

    solution_input = 6217

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    all_sample_solutions = [32, 33, 55, 103]  # 4 samples, with the following answers

    # The example sample
    for idx in range(len(all_sample_solutions)):
        start_time = time.time()
        sample_path = parent_path / "Puzzles" / "2026" / day / f"Sample{idx + 5}.txt"
        sample_list = read_lines(sample_path)
        sample_solution = solve_puzzle(sample_list)
        solution_sample = all_sample_solutions[idx]
        print(
            f"Output : {sample_solution}, Solution = {solution_sample}, Valid = {sample_solution == solution_sample}, "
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
