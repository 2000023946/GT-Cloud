import socket
import subprocess
import sys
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
            raise RuntimeError(f"{service} is not running on port {port}.")


def run_get_job_resources(job_id):
    print("\n========== GET JOB RESOURCES INTEGRATION TEST ==========")
    print(f"Job ID: {job_id}")

    result = subprocess.run(
        ["npm", "start", "--", "resources", job_id],
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
    )

    print("\n========== CLIENT OUTPUT ==========")
    print(result.stdout, end="")
    print(result.stderr, end="", file=sys.stderr)

    if result.returncode != 0:
        raise RuntimeError("Get job resources failed.")

    print("\n========== TEST RESULT ==========")
    print("GET JOB RESOURCES INTEGRATION TEST PASSED.")


def main():
    if len(sys.argv) != 2:
        print("Usage: python get_job_resources.py <job-id>")
        sys.exit(1)

    job_id = sys.argv[1].strip()
    job_id = job_id.replace("\x1b[200~", "").replace("\x1b[201~", "").strip()
    job_id = job_id.rstrip("~")

    try:
        check_services()
        run_get_job_resources(job_id)
    except Exception as error:
        print(f"\nINTEGRATION TEST FAILED: {error}")
        sys.exit(1)


if __name__ == "__main__":
    main()