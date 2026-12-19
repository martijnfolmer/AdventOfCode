import time

import day1_1
import day1_2


if __name__ == "__main__":
    t1 = time.time()

    day1_1.run()
    day1_2.run()

    print(f"\nCurrent total runtime : {round((time.time()- t1)*1000)} ms")
