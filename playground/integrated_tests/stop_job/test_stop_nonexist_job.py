
import subprocess
import sys
import re
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent.parent.parent
CLIENT_DIR = ROOT / "client"


def run_stop_job(job_id):
    command = [
        "npm",
        "start",
        "--",
        "stop",
        job_id,
    ]

    result = subprocess.run(
        command,
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
    )

    output = result.stdout + result.stderr
    return result, output


def extract_status_code(output):
    match = re.search(r"Failed to stop job \((\d+)\):", output)

    if match:
        return int(match.group(1))

    return None


def main():
    nonexistent_job_id = "nonexistent-job-id-12345"

    result, output = run_stop_job(nonexistent_job_id)

    status_code = extract_status_code(output)

    if result.returncode == 0:
        print("FAILED: Expected stopping a nonexistent job to fail.")
        sys.exit(1)

    if status_code is None:
        print("FAILED: Could not determine HTTP status code.")
        sys.exit(1)

    if status_code != 404:
        print(
            f"FAILED: Expected HTTP 404, but received HTTP {status_code}."
        )
        sys.exit(1)

    print(
        f"PASSED: Stopping nonexistent job returned HTTP {status_code}."
    )


if __name__ == "__main__":
    main()
