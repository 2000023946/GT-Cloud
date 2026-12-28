
import json
import re
import subprocess
import sys
import tempfile
import os
import time
import urllib.request
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent.parent.parent
CLIENT_DIR = ROOT / "client"

DATA_PLANE_CONTAINER = "gt-cloud-data-plane"
CONTROL_PLANE_CONTAINER = "gt-cloud-control-plane"
CODE_DIRECTORY = "./code_storage"
DATA_PLANE_PORT = 8000


def run_submit_job(job):
    with tempfile.TemporaryDirectory() as directory:
        manifest = Path(directory) / "job.json"
        manifest.write_text(json.dumps(job))

        result = subprocess.run(
            ["npm", "start", "--", "submit", str(manifest)],
            cwd=CLIENT_DIR,
            capture_output=True,
            text=True,
        )

    output = result.stdout + result.stderr
    return result, output


def extract_status_code(output):
    match = re.search(r"Failed to submit job \((\d+)\):", output)

    if match:
        return int(match.group(1))

    return None


def count_stored_code_files():
    # The control plane stores each submission as code_storage/<uuid>/<file>.
    result = subprocess.run(
        [
            "docker", "exec", CONTROL_PLANE_CONTAINER,
            "sh", "-c", f"find {CODE_DIRECTORY} -type f 2>/dev/null | wc -l",
        ],
        capture_output=True,
        text=True,
        check=True,
    )

    return int(result.stdout.strip())


def set_data_plane_running(running):
    action = "start" if running else "stop"

    subprocess.run(
        ["docker", action, DATA_PLANE_CONTAINER],
        capture_output=True,
        check=True,
    )


def wait_for_data_plane(timeout_seconds=300):
    # The data plane compiles on container start, so it is not ready right away.
    deadline = time.time() + timeout_seconds

    while time.time() < deadline:
        try:
            data_plane_host = os.getenv("DATA_PLANE_HOST", "localhost")
            data_plane_port = int(os.getenv("DATA_PLANE_PORT", "8000"))
            url = f"http://{data_plane_host}:{data_plane_port}/jobs"
            with urllib.request.urlopen(url, timeout=2) as response:
                if response.status == 200:
                    return
        except OSError:
            pass

        time.sleep(2)

    raise RuntimeError("Data plane did not come back after the test.")


def main():
    stored_before = count_stored_code_files()
    set_data_plane_running(False)

    try:
        with tempfile.TemporaryDirectory() as directory:
            code_file = Path(directory) / "hello.py"
            code_file.write_text("print('hello')\n")

            job = {
                "id": "data-plane-down",
                "app": {
                    "id": "data-plane-down",
                    "codePath": str(code_file),
                    "command": "python3 hello.py",
                },
                "resources": {"cpu": 1, "memory": 128},
            }

            result, output = run_submit_job(job)

        stored_after = count_stored_code_files()

    finally:
        set_data_plane_running(True)
        wait_for_data_plane()

    status_code = extract_status_code(output)

    if result.returncode == 0:
        print("FAILED: Expected submitting while the data plane is down to fail.")
        sys.exit(1)

    if status_code != 500:
        print(f"FAILED: Expected HTTP 500, but received HTTP {status_code}.")
        sys.exit(1)

    if "DATA_PLANE_FAILED" not in output:
        print("FAILED: Expected error type DATA_PLANE_FAILED.")
        sys.exit(1)

    if stored_after != stored_before:
        print(
            "FAILED: Expected the saved code to be rolled back, "
            f"but stored files went from {stored_before} to {stored_after}."
        )
        sys.exit(1)

    print(f"PASSED: Data plane down returned HTTP {status_code} and left no stored code.")


if __name__ == "__main__":
    main()
