import time

import day1_1
import day1_2
import day2_1
import day2_2
import day3_1
import day3_2
import day4_1
import day4_2
import day5_1
import day5_2
import day6_1
import day6_2
import day7_1
import day7_2
import day8_1
import day8_2


def run_all():

    day1_1.run()
    day1_2.run()

    day2_1.run()
    day2_2.run()

    day3_1.run()
    day3_2.run()

    day4_1.run()
    day4_2.run()

    day5_1.run()
    day5_2.run()

    day6_1.run()
    day6_2.run()

    day7_1.run()
    day7_2.run()

    day8_1.run()
    day8_2.run()


if __name__ == "__main__":

    # run the average over a few loops
    t1 = time.time()
    run_n = 1
    for _ in range(run_n):
        run_all()
    print(f"\nAverage total runtime over {run_n} loops: {round((time.time()- t1)*1000)/run_n} ms")