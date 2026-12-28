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


def run_stop_job(job_id):
    print(
        "\n========== INTEGRATION TEST: STOP JOB ==========\n",
        flush=True,
    )

    command = [
        "npm",
        "start",
        "--",
        "stop",
        job_id,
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
        raise RuntimeError(
            f"Stop job client exited with code {result.returncode}."
        )

    print("\n========== TEST RESULT ==========", flush=True)
    print(f"Job ID: {job_id}", flush=True)
    print("STOP JOB INTEGRATION TEST PASSED.", flush=True)


def main():
    if len(sys.argv) != 2:
        print(
            "Usage: python integration_tests/stop_job.py <job-id>",
            flush=True,
        )
        sys.exit(1)

    job_id = sys.argv[1]

    try:
        check_services()
        run_stop_job(job_id)

    except Exception as error:
        print(f"\nINTEGRATION TEST FAILED: {error}", flush=True)
        sys.exit(1)


if __name__ == "__main__":
    main()