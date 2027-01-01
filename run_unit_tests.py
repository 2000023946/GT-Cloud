
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed


SERVICES = [
    "control-plane-test",
    "data-plane-test",
    "client-test",
]

COMPOSE_FILE = "compose.test.yaml"


def execute(command):
    return subprocess.run(
        command,
        text=True,
        capture_output=True,
    )


def run_test(compose, service):
    command = compose + [
        "run",
        "--rm",
        "--no-deps",
        service,
    ]

    return service, execute(command)


def run_component_tests():
    compose = [
        "docker",
        "compose",
        "-f",
        COMPOSE_FILE,
    ]

    print("\n========================================")
    print("       GT-CLOUD COMPONENT TESTS")
    print("========================================\n")

    # Phase 1: Build all three CICD images.
    print("Building component CICD images...\n")

    result = execute(compose + [
        "build",
        *SERVICES,
    ])

    if result.stdout:
        print(result.stdout)

    if result.stderr:
        print(result.stderr)

    if result.returncode != 0:
        print("CICD image build failed.")
        return 1

    # Phase 2: Run all three test suites concurrently.
    print("\nRunning component test suites concurrently...\n")

    results = {}

    with ThreadPoolExecutor(max_workers=len(SERVICES)) as executor:
        futures = {
            executor.submit(run_test, compose, service): service
            for service in SERVICES
        }

        for future in as_completed(futures):
            service, result = future.result()

            results[service] = result.returncode == 0

            print(f"\n{'=' * 50}")
            print(f"{service}: {'PASS' if results[service] else 'FAIL'}")
            print(f"Exit code: {result.returncode}")
            print(f"{'=' * 50}\n")

            if result.stdout:
                print(result.stdout)

            if result.stderr:
                print(result.stderr)

    # Phase 3: Aggregate results.
    print("\n========================================")
    print("       COMPONENT TEST RESULTS")
    print("========================================\n")

    for service in SERVICES:
        passed = results[service]
        print(f"{service}: {'PASS' if passed else 'FAIL'}")

    all_passed = all(results.values())

    print("\n========================================")
    print(f"OVERALL RESULT: {'PASS' if all_passed else 'FAIL'}")
    print("========================================\n")

    return 0 if all_passed else 1


if __name__ == "__main__":
    sys.exit(run_component_tests())
