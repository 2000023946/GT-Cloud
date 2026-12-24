import time
import random
import sys

print("Hello from the GT-Cloud Math Workload!", flush=True)

iteration = 1

while True:
    if random.random() < 0.3:
        print(
            f"ERROR: Simulated failure during iteration {iteration}",
            file=sys.stderr,
            flush=True,
        )
    else:
        print(
            f"Running workload iteration {iteration}",
            flush=True,
        )

    iteration += 1
    time.sleep(3)