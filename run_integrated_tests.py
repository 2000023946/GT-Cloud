
import subprocess
import sys


APP_COMPOSE_FILE = "compose.yaml"


def execute(command):
    return subprocess.run(
        command,
        text=True,
        capture_output=True,
    )


def print_output(result):
    if result.stdout:
        print(result.stdout)

    if result.stderr:
        print(result.stderr)


def run_playground_tests():
    app_compose = [
        "docker", "compose",
        "-f", APP_COMPOSE_FILE,
    ]

    print("\n========================================")
    print("       GT-CLOUD PLAYGROUND TESTS")
    print("========================================\n")

    # Phase 1: Build normal application images.
    print("Building application images...\n")

    result = execute(app_compose + ["build"])
    print_output(result)

    if result.returncode != 0:
        print("Application image build failed.")
        return 1

    # Phase 2: Start application and wait until healthy.
    print("\nStarting application containers and waiting for health checks...\n")

    result = execute(app_compose + [
        "up",
        "-d",
        "--wait",
    ])

    print_output(result)

    if result.returncode != 0:
        print("Application startup or health checks failed.")
        return 1

    print("\nAll application containers are ready.")

    # Phase 3: Run Playground integration tests directly.
    print("\nRunning Playground integration tests...\n")

    result = execute([
        "python3",
        "-m",
        "unittest",
        "discover",
        "-s", "playground/integrated_tests",
        "-p", "test_*.py",
        "-v",
    ])

    print_output(result)

    passed = result.returncode == 0

    print("\n========================================")
    print(f"PLAYGROUND RESULT: {'PASS' if passed else 'FAIL'}")
    print("========================================\n")

    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(run_playground_tests())
