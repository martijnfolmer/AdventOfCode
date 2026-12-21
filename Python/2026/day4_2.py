import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent.parent))

# noinspection PyUnresolvedReferences
from Helpers.AdventOfCode.standard import read_lines


def solve_puzzle(_input_list: list):
    """
        Same as part 1, but it is just one giant barcode
    """
    totLine = ""
    for line in _input_list:
        totLine += line

    score = get_smallest_repeating_pattern_score(totLine)
    return score


def get_smallest_repeating_pattern_score(line: str) -> int:
    """
    For a pattern of length pattern_len to be valid, every non-'?' character
    at index i must match the non-'?' character at i%pattern_len.
    Tries every possible pattern length from 1 to the length of the line.
    """
    n = len(line)

    # Try every possible pattern length from shortest (1) to full line (n)
    for pattern_len in range(1, n + 1):
        pattern: list = [None] * pattern_len

        for i, c in enumerate(line):
            if c == "?":
                continue

            slot = i % pattern_len
            if pattern[slot] is None:
                pattern[slot] = c
            elif pattern[slot] != c:
                break  # Conflict! we need to try the next one
        else:
            # This only executes if the inner loop did NOT hit 'break'
            # Meaning every non-'?' aligned with a valid pattern
            return pattern_len

    return n


def run():

    day = "Day4"
    part = "2"
    solution_sample1 = 16
    solution_input = 1989

    parent_path = Path(__file__).resolve().parents[2]

    print(f"\nRunning {day}, part {part}")

    # The example sample
    start_time = time.time()
    sample_path = parent_path / "Puzzles" / "2026" / day / "Sample2.txt"
    sample_list = read_lines(sample_path)
    sample_solution = solve_puzzle(sample_list)
    print(f"Output : {sample_solution}, Solution = {solution_sample1}, Valid = {sample_solution == solution_sample1}, "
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
