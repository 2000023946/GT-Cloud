import subprocess
import sys
from pathlib import Path


PLAYGROUND_DIR = Path(__file__).resolve().parent
TESTS = [
    PLAYGROUND_DIR / "test_playground.py",
    PLAYGROUND_DIR / "integrated_tests" / "stop_job" / "test_stop_empty_job_id.py",
    PLAYGROUND_DIR / "integrated_tests" / "start_job" / "test_start_data_plane_down.py",
]


def main():
    failures = []

    for test_file in TESTS:
        print(f"\nRunning {test_file.relative_to(PLAYGROUND_DIR)}", flush=True)
        result = subprocess.run(
            [sys.executable, str(test_file)],
            cwd=PLAYGROUND_DIR,
        )
        if result.returncode != 0:
            failures.append(test_file.relative_to(PLAYGROUND_DIR).as_posix())

    if failures:
        print("\nFAILED INTEGRATION TESTS:", flush=True)
        for failure in failures:
            print(f"  - {failure}", flush=True)
        sys.exit(1)

    print("\nALL PLAYGROUND INTEGRATION TESTS PASSED.", flush=True)


if __name__ == "__main__":
    main()
