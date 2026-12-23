import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines, permutations_with_replacement_non_fixed_length


def solve_puzzle(_input_list: list):
    all_commands = _input_list[0].split(" ")

    all_permutations = permutations_with_replacement_non_fixed_length(all_commands, 3)
    all_values = []
    for perm in all_permutations:
        current_value = 0
        for command in perm:

            if 'bksp' in command:
                current_value = com_bckspace(current_value)
            elif 'oct' in command:
                current_value = com_oct(current_value)
            elif '->' in command:
                val1 = command[1]
                val2 = command[4]
                current_value = com_replace(current_value, val1, val2)
            elif '/' in command:
                current_value = com_divide(current_value, int(command[2]))
            elif '*' in command:
                current_value = com_multiply(current_value, int(command[2]))
            else:
                current_value = com_append(current_value, int(command[1]))
        all_values.append(current_value)

    return sum(set(all_values))


def com_append(_val, _append):
    return int(str(_val) + str(_append))


def com_multiply(_val, _multiply_by):
    return _val * _multiply_by


def com_divide(_val, _divide_by):
    return _val // _divide_by


def com_replace(_val, _change_from, _change_to):
    return int(str(_val).replace(_change_from, _change_to))


# run all of the commands
def com_oct(_val):
    return int(oct(_val)[2:])


def com_bckspace(_val):
    if len(str(_val)) > 1:
        return int(str(_val)[:-1])
    else:
        return 0


def run():
    day = "Day5"
    part = "1"
    solution_sample1 = 4268
    solution_input = 14845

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
          f"it took {round((time.time() - start_time) * 1000)} ms")


if __name__ == "__main__":
    run()
