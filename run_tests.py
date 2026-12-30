
import subprocess
import sys
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parent

COMPOSE_FILES = [
    "-f",
    str(ROOT / "compose.yaml"),
    "-f",
    str(ROOT / "compose.test.yaml"),
]

APPLICATION_SERVICES = [
    "data-plane",
    "control-plane",
]

TEST_SERVICES = [
    "control-plane-test",
    "data-plane-test",
    "client-test",
    "playground-test",
]

HEALTH_TIMEOUT = 180
TEST_TIMEOUT = 1800
POLL_INTERVAL = 2


def compose_command(*args):
    return ["docker", "compose", *COMPOSE_FILES, *args]


def run_command(command):
    return subprocess.run(command, cwd=ROOT)


def get_container_id(service):
    result = subprocess.run(
        compose_command("ps", "-a", "-q", service),
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )

    container_id = result.stdout.strip()

    if not container_id:
        raise RuntimeError(f"No container found for {service}")

    return container_id


def inspect_container(container_id, format_string):
    result = subprocess.run(
        [
            "docker",
            "inspect",
            "--format",
            format_string,
            container_id,
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )

    return result.stdout.strip()


def get_test_status(container_id):
    state = inspect_container(
        container_id,
        "{{.State.Status}}|{{.State.ExitCode}}",
    )

    status, exit_code = state.split("|")
    return status, int(exit_code)


def print_service_logs(service):
    print("\n" + "=" * 60, flush=True)
    print(f"TEST OUTPUT: {service}", flush=True)
    print("=" * 60 + "\n", flush=True)

    result = subprocess.run(
        compose_command("logs", "--no-color", service),
        cwd=ROOT,
    )

    if result.returncode != 0:
        print(f"WARNING: Could not retrieve logs for {service}.")


def wait_for_application_services():
    print("\nWaiting for application services to become healthy...\n")

    containers = {
        service: get_container_id(service)
        for service in APPLICATION_SERVICES
    }

    deadline = time.monotonic() + HEALTH_TIMEOUT

    while time.monotonic() < deadline:
        all_healthy = True

        for service, container_id in containers.items():
            status = inspect_container(
                container_id,
                "{{if .State.Health}}{{.State.Health.Status}}{{else}}{{.State.Status}}{{end}}",
            )

            print(f"{service}: {status}")

            if status in ("unhealthy", "exited", "dead"):
                raise RuntimeError(
                    f"Application service {service} failed to start."
                )

            if status != "healthy":
                all_healthy = False

        if all_healthy:
            print("\nApplication services are healthy.\n")
            return

        time.sleep(POLL_INTERVAL)

    raise TimeoutError("Application services did not become healthy in time.")


def start_application():
    print("\n========================================")
    print("STARTING APPLICATION SERVICES")
    print("========================================\n")

    command = compose_command(
        "up",
        "-d",
        "--build",
        "--force-recreate",
        *APPLICATION_SERVICES,
    )

    result = run_command(command)

    if result.returncode != 0:
        raise RuntimeError("Failed to start application services.")

    wait_for_application_services()


def start_tests():
    print("\n========================================")
    print("STARTING ALL FOUR TEST CONTAINERS")
    print("========================================\n")

    command = compose_command(
        "up",
        "-d",
        "--build",
        "--force-recreate",
        *TEST_SERVICES,
    )

    result = run_command(command)

    if result.returncode != 0:
        raise RuntimeError("Failed to start test containers.")


def stop_remaining_tests(remaining_services, containers, results, cancelled):
    if not remaining_services:
        return

    print("\n========================================")
    print("STOPPING REMAINING TEST CONTAINERS")
    print("========================================\n")

    # Check which containers have already finished before stopping.
    still_running = []

    for service in remaining_services:
        status, exit_code = get_test_status(containers[service])

        if status in ("exited", "dead"):
            results[service] = exit_code

            if exit_code == 0:
                print(f"PASSED: {service}")
            else:
                print(f"FAILED: {service} (exit code {exit_code})")
                print_service_logs(service)
        else:
            still_running.append(service)

    if still_running:
        for service in still_running:
            print(f"Stopping: {service}")

        result = run_command(
            compose_command("stop", *still_running)
        )

        if result.returncode != 0:
            print("WARNING: Some test containers may not have stopped cleanly.")

    # Inspect again after stopping to distinguish completed tests
    # from tests actually cancelled by fail-fast.
    for service in still_running:
        status, exit_code = get_test_status(containers[service])

        if status in ("exited", "dead"):
            results[service] = exit_code

            if exit_code == 0:
                print(f"PASSED: {service}")
            elif exit_code != 143:
                print(f"FAILED: {service} (exit code {exit_code})")
                print_service_logs(service)
            else:
                cancelled.add(service)
                results[service] = 143
        else:
            cancelled.add(service)
            results[service] = 143


def wait_for_tests():
    print("\n========================================")
    print("MONITORING TEST CONTAINERS")
    print("========================================\n")

    containers = {
        service: get_container_id(service)
        for service in TEST_SERVICES
    }

    deadline = time.monotonic() + TEST_TIMEOUT
    results = {}
    cancelled = set()

    while time.monotonic() < deadline:
        for service, container_id in containers.items():
            if service in results:
                continue

            status, exit_code = get_test_status(container_id)

            if status in ("exited", "dead"):
                results[service] = exit_code

                if exit_code != 0:
                    print(
                        f"\nFAILED: {service} (exit code {exit_code})",
                        flush=True,
                    )

                    # Print the actual failure before stopping anything.
                    print_service_logs(service)

                    remaining = [
                        other
                        for other in TEST_SERVICES
                        if other not in results
                    ]

                    stop_remaining_tests(
                        remaining,
                        containers,
                        results,
                        cancelled,
                    )

                    return results, cancelled

                print(f"PASSED: {service}", flush=True)

        if len(results) == len(TEST_SERVICES):
            return results, cancelled

        time.sleep(POLL_INTERVAL)

    raise TimeoutError("Test containers did not finish before the timeout.")


def print_test_logs():
    print("\n========================================")
    print("TEST OUTPUT")
    print("========================================")

    for service in TEST_SERVICES:
        print_service_logs(service)


def print_summary(results, cancelled):
    print("\n========================================")
    print("GT-CLOUD CI SUMMARY")
    print("========================================\n")

    failed = []

    for service in TEST_SERVICES:
        exit_code = results.get(service)

        if service in cancelled:
            print(f"STOPPED: {service} (another test failed)")
            failed.append(service)

        elif exit_code is None:
            print(f"NOT COMPLETED: {service}")
            failed.append(service)

        elif exit_code == 0:
            print(f"PASSED: {service}")

        else:
            print(f"FAILED: {service} (exit code {exit_code})")
            failed.append(service)

    passed = sum(
        1 for service in TEST_SERVICES
        if results.get(service) == 0
    )

    print(f"\nTotal suites: {len(TEST_SERVICES)}")
    print(f"Passed: {passed}")
    print(f"Failed or stopped: {len(failed)}")

    if failed:
        print("\nCI FAILED.")
        return 1

    print("\nALL TEST SUITES PASSED.")
    return 0


def cleanup():
    print("\n========================================")
    print("CLEANING UP")
    print("========================================\n")

    subprocess.run(
        compose_command("down", "--remove-orphans"),
        cwd=ROOT,
    )


def main():
    exit_code = 1

    try:
        start_application()
        start_tests()

        results, cancelled = wait_for_tests()

        # Only print all test logs when every suite has finished.
        # Failure logs are already printed immediately.
        if not cancelled and all(
            results.get(service) == 0
            for service in TEST_SERVICES
        ):
            print_test_logs()

        exit_code = print_summary(results, cancelled)

    except (
        RuntimeError,
        TimeoutError,
        subprocess.CalledProcessError,
        OSError,
    ) as error:
        print(f"\nCI ERROR: {error}", file=sys.stderr)
        exit_code = 1

    finally:
        cleanup()

    return exit_code


if __name__ == "__main__":
    sys.exit(main())
