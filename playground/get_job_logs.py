
import socket
import subprocess
import sys
import json
import os
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
CLIENT_DIR = ROOT / "client"

DATA_PLANE_HOST = os.getenv("DATA_PLANE_HOST", "localhost")
DATA_PLANE_PORT = int(os.getenv("DATA_PLANE_PORT", "8000"))
CONTROL_PLANE_HOST = os.getenv("CONTROL_PLANE_HOST", "localhost")
CONTROL_PLANE_PORT = int(os.getenv("CONTROL_PLANE_PORT", "8080"))


def check_services():
    for host, port, service in [
        (DATA_PLANE_HOST, DATA_PLANE_PORT, "Data plane"),
        (CONTROL_PLANE_HOST, CONTROL_PLANE_PORT, "Control plane"),
    ]:
        try:
            with socket.create_connection((host, port), timeout=2):
                print(f"{service} is running on port {port}.")
        except OSError:
            raise RuntimeError(
                f"{service} is not running on port {port}."
            )


def run_get_job_logs(job_id):
    print("\n========== GET JOB LOGS INTEGRATION TEST ==========")
    print(f"Job ID: {job_id}")

    result = subprocess.run(
        ["npm", "start", "--", "logs", job_id],
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
    )

    if result.returncode != 0:
        if result.stdout:
            print(result.stdout)
        if result.stderr:
            print(result.stderr)

        raise RuntimeError(
            f"Get job logs client exited with code {result.returncode}."
        )

    print("\n========== CLIENT OUTPUT ==========")

    output = result.stdout

    response_prefix = "[HttpGetJobLogs] Response body: "
    response_line = next(
        (line for line in output.splitlines()
         if line.startswith(response_prefix)),
        None,
    )

    if response_line:
        response_body = response_line[len(response_prefix):]
        logs = json.loads(response_body)

        print(f"\nJob ID: {job_id}")

        print("\n========== STDOUT ==========")
        print(logs["Stdout"] if logs["Stdout"] else "No stdout output.")

        print("\n========== STDERR ==========")
        print(logs["Stderr"] if logs["Stderr"] else "No stderr output.")

    else:
        print(output)

    print("\n========== TEST RESULT ==========")
    print(f"Job ID: {job_id}")
    print("GET JOB LOGS INTEGRATION TEST PASSED.")


def main():
    if len(sys.argv) != 2:
        print("Usage: python integration_tests/get_job_logs.py <job-id>")
        sys.exit(1)

    job_id = sys.argv[1]

    try:
        check_services()
        run_get_job_logs(job_id)
    except Exception as error:
        print(f"\nINTEGRATION TEST FAILED: {error}")
        sys.exit(1)


if __name__ == "__main__":
    main()
