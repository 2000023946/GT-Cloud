import json
import re
import socket
import os
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
CLIENT_DIR = ROOT / "client"

DATA_PLANE_HOST = os.getenv("DATA_PLANE_HOST", "localhost")
DATA_PLANE_PORT = int(os.getenv("DATA_PLANE_PORT", "8000"))
CONTROL_PLANE_HOST = os.getenv("CONTROL_PLANE_HOST", "localhost")
CONTROL_PLANE_PORT = int(os.getenv("CONTROL_PLANE_PORT", "8080"))


def check_services():
    print("\n========== CHECK GT-CLOUD SERVICES ==========\n", flush=True)

    for name, host, port in [
        ("Rust data plane", DATA_PLANE_HOST, DATA_PLANE_PORT),
        ("Go control plane", CONTROL_PLANE_HOST, CONTROL_PLANE_PORT),
    ]:
        try:
            with socket.create_connection((host, port), timeout=2):
                print(f"{name} is running.", flush=True)

        except OSError:
            raise RuntimeError(
                f"{name} is unavailable on port {port}."
            )


def run_start_job(job_directory):
    print(
        "\n========== INTEGRATION TEST: START JOB ==========\n",
        flush=True,
    )

    job_file = (Path.cwd() / job_directory / "job.json").resolve()

    if not job_file.is_file():
        raise FileNotFoundError(
            f"Job configuration file not found: {job_file}"
        )

    command = [
        "npm",
        "start",
        "--",
        "submit",
        str(job_file),
    ]

    print("Running:", " ".join(command), flush=True)

    result = subprocess.run(
        command,
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
        check=False,
    )

    output = result.stdout + result.stderr

    print("\n========== CLIENT OUTPUT ==========", flush=True)
    print(output, flush=True)

    if result.returncode != 0:
        print("\n========== RAW FAILURE OUTPUT ==========", flush=True)

        print("\nSTDOUT:", flush=True)
        print(result.stdout, flush=True)

        print("\nSTDERR:", flush=True)
        print(result.stderr, flush=True)

        print("\nEXIT CODE:", result.returncode, flush=True)

        print("\n=======================================", flush=True)

        raise RuntimeError(
            f"Start job client exited with code {result.returncode}."
        )

    match = re.search(
        r"Submitted job:\s*(\{.*?\})",
        output,
        re.DOTALL,
    )

    if not match:
        raise RuntimeError("Could not find the submitted job response.")

    response = json.loads(match.group(1))

    if response.get("IsError") is not False:
        raise RuntimeError(
            f"Job submission failed: {response.get('Message', response)}"
        )

    print("START JOB PASSED.", flush=True)


def main():
    if len(sys.argv) != 2:
        print(
            "Usage: python3 start_job.py <job-directory>\n"
            "Example: python3 start_job.py workloads/hello_python"
        )
        sys.exit(1)

    job_directory = Path(sys.argv[1])

    try:
        check_services()
        run_start_job(job_directory)

        print("\n========== TEST RESULT ==========", flush=True)
        print("START JOB: PASSED", flush=True)
        print("START JOB INTEGRATION TEST PASSED.", flush=True)

    except Exception as error:
        print(f"\nINTEGRATION TEST FAILED: {error}", flush=True)
        sys.exit(1)


if __name__ == "__main__":
    main()