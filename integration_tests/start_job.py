
import json
import re
import socket
import subprocess
import sys
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent

BUILD_SCRIPT = ROOT / "integration_tests" / "build.py"
CLIENT_DIR = ROOT / "client"

JOB_FILE = "../integration_tests/test_jobs/hello_python/job.json"

DATA_PLANE_PORT = 8000
CONTROL_PLANE_PORT = 8080


def wait_for_port(port, process, timeout=120):
    print(f"\nWaiting for port {port}...", flush=True)

    deadline = time.time() + timeout

    while time.time() < deadline:

        if process.poll() is not None:
            raise RuntimeError(
                f"build.py exited unexpectedly with code "
                f"{process.returncode}"
            )

        try:
            with socket.create_connection(
                ("localhost", port),
                timeout=1,
            ):
                print(f"Port {port} is ready.", flush=True)
                return

        except OSError:
            time.sleep(1)

    raise TimeoutError(f"Timed out waiting for port {port}.")


def start_system():
    print("\n========== START GT-CLOUD ==========\n", flush=True)

    return subprocess.Popen(
        [sys.executable, str(BUILD_SCRIPT)],
        cwd=ROOT,
        start_new_session=True,
    )


def run_start_job():
    print(
        "\n========== INTEGRATION TEST: START JOB ==========\n",
        flush=True,
    )

    command = [
        "npm",
        "start",
        "--",
        "submit",
        JOB_FILE,
    ]

    print("Running:", " ".join(command), flush=True)

    result = subprocess.run(
        command,
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
        check=False,
    )

    print("\n========== CLIENT OUTPUT ==========", flush=True)
    print(result.stdout, flush=True)

    if result.stderr:
        print(result.stderr, file=sys.stderr, flush=True)

    if result.returncode != 0:
        raise RuntimeError(
            f"Client exited with code {result.returncode}."
        )

    match = re.search(
        r"Submitted job:\s*(\{.*?\})",
        result.stdout,
        re.DOTALL,
    )

    if not match:
        raise RuntimeError(
            "Could not find the submitted job response in client output."
        )

    try:
        response = json.loads(match.group(1))

    except json.JSONDecodeError as error:
        raise RuntimeError(
            f"Could not parse the job response as JSON: {error}"
        ) from error

    if response.get("IsError") is not False:
        raise RuntimeError(
            f"Job submission failed: "
            f"{response.get('Message', response)}"
        )

    print("\n========== TEST RESULT ==========", flush=True)
    print("START JOB INTEGRATION TEST PASSED.", flush=True)
    print(f"Server response: {response.get('Message')}", flush=True)


def stop_system(process):
    if process is None or process.poll() is not None:
        return

    print("\n========== STOP GT-CLOUD ==========\n", flush=True)
    print("Sending Ctrl+C to build.py...", flush=True)

    process.send_signal(2)

    try:
        process.wait(timeout=30)

    except subprocess.TimeoutExpired:
        print(
            "build.py did not exit. Terminating it...",
            flush=True,
        )

        process.terminate()

        try:
            process.wait(timeout=10)

        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


def main():
    system_process = None

    try:
        system_process = start_system()

        wait_for_port(DATA_PLANE_PORT, system_process)
        wait_for_port(CONTROL_PLANE_PORT, system_process)

        run_start_job()

        print("\n========== GT-CLOUD IS RUNNING ==========", flush=True)
        print("Start Job test completed successfully.", flush=True)
        print("Press Ctrl+C to stop GT-Cloud and clean up.\n", flush=True)

        while system_process.poll() is None:
            time.sleep(1)

        raise RuntimeError(
            "GT-Cloud build process exited unexpectedly."
        )

    except KeyboardInterrupt:
        print("\n\nCtrl+C received.", flush=True)

    except Exception as error:
        print(f"\nINTEGRATION TEST FAILED: {error}", flush=True)
        raise

    finally:
        if system_process is not None:
            stop_system(system_process)

        print(
            "\nGT-Cloud integration test runner exited.",
            flush=True,
        )


if __name__ == "__main__":
    main()
