import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[3]
CLIENT_DIR = ROOT / "client"


def main():
    nonexistent_job_id = "nonexistent-job-id-12345"

    result = subprocess.run(
        ["npm", "start", "--", "logs", nonexistent_job_id],
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
    )

    output = result.stdout + result.stderr


    if result.returncode == 0:
        print("FAILED: Expected getting logs for a nonexistent job to fail.")
        sys.exit(1)

    if "404" not in output:
        print("FAILED: Expected HTTP 404 in CLI output.")
        sys.exit(1)

    print("\n========== TEST RESULT ==========")
    print("PASSED: Nonexistent job returned HTTP 404.")


if __name__ == "__main__":
    main()