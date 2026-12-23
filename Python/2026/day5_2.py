import sys
import time
from collections import deque
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


def solve_puzzle(_input_list: list):
    all_commands = _input_list[0].split(" ")

    all_reachable_num = {0}
    queue = deque([0])

    while queue:
        current_value = queue.popleft()

        for command in all_commands:
            next_value = apply_command(current_value, command)
            if next_value not in all_reachable_num:
                all_reachable_num.add(next_value)
                queue.append(next_value)

    return sum(all_reachable_num)


def apply_command(current_value, command):
    if 'bksp' in command:
        return com_bckspace(current_value)
    elif 'oct' in command:
        return com_oct(current_value)
    elif '->' in command:
        val1 = command[1]
        val2 = command[4]
        return com_replace(current_value, val1, val2)
    elif '/' in command:
        return com_divide(current_value, int(command[2]))
    elif '*' in command:
        return com_multiply(current_value, int(command[2]))
    else:
        return com_append(current_value, int(command[1]))


def com_append(_val, _append):
    new_val = int(str(_val) + str(_append))
    if new_val > 9999:
        return _val
    else:
        return new_val


def com_multiply(_val, _multiply_by):
    new_val = _val * _multiply_by
    if new_val > 9999:
        return _val
    else:
        return new_val


def com_divide(_val, _divide_by):
    return _val // _divide_by


def com_replace(_val, _change_from, _change_to):
    return int(str(_val).replace(_change_from, _change_to))


def com_oct(_val):
    new_val = int(oct(_val)[2:])
    if new_val > 9999:
        return _val
    else:
        return new_val


def com_bckspace(_val):
    if len(str(_val)) > 1:
        return int(str(_val)[:-1])
    else:
        return 0


def run():
    day = "Day5"
    part = "2"
    solution_sample1 = 35332647
    solution_input = 42224328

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
