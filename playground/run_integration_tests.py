
import subprocess
import sys
from pathlib import Path


PLAYGROUND_DIR = Path(__file__).resolve().parent
INTEGRATION_TESTS_DIR = PLAYGROUND_DIR / "integrated_tests"


def main():
    if not INTEGRATION_TESTS_DIR.exists():
        print("ERROR: integrated_tests directory not found.", flush=True)
        sys.exit(1)

    test_files = sorted(
        INTEGRATION_TESTS_DIR.rglob("test_*.py")
    )

    if not test_files:
        print("ERROR: No integration tests found.", flush=True)
        sys.exit(1)

    failures = []

    print(f"Discovered {len(test_files)} integration tests.", flush=True)

    for test_file in test_files:
        relative_path = test_file.relative_to(PLAYGROUND_DIR)

        print(f"\n{'=' * 60}", flush=True)
        print(f"Running: {relative_path}", flush=True)
        print(f"{'=' * 60}", flush=True)

        result = subprocess.run(
            [sys.executable, str(test_file)],
            cwd=PLAYGROUND_DIR,
            capture_output=True,
            text=True,
        )

        if result.returncode != 0:
            failures.append(relative_path.as_posix())

            print(f"\nFAILED: {relative_path}", flush=True)
            print("\n========== FAILURE OUTPUT ==========", flush=True)

            if result.stdout:
                print(result.stdout, flush=True)

            if result.stderr:
                print(result.stderr, file=sys.stderr, flush=True)

            print("========== END FAILURE OUTPUT ==========", flush=True)

        else:
            print(f"\nPASSED: {relative_path}", flush=True)

    print(f"\n{'=' * 60}", flush=True)
    print("INTEGRATION TEST SUMMARY")
    print(f"{'=' * 60}", flush=True)

    print(f"Total tests: {len(test_files)}", flush=True)
    print(f"Passed: {len(test_files) - len(failures)}", flush=True)
    print(f"Failed: {len(failures)}", flush=True)

    if failures:
        print("\nFAILED TESTS:", flush=True)

        for failure in failures:
            print(f"  - {failure}", flush=True)

        sys.exit(1)

    print("\nALL INTEGRATION TESTS PASSED.", flush=True)


if __name__ == "__main__":
    main()
