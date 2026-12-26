
import json
import re
import subprocess
import sys
import tempfile
import time
import uuid
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent.parent.parent
CLIENT_DIR = ROOT / "client"


def run_client(*args):
    result = subprocess.run(
        ["npm", "start", "--", *args],
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
    )

    output = result.stdout + result.stderr
    return result, output


def extract_response_body(output, marker):
    match = re.search(re.escape(marker) + r"\s*(\{.*\})", output)

    if match:
        return json.loads(match.group(1))

    return None


def find_job_id(name):
    _, output = run_client("list")
    body = extract_response_body(output, "[HttpGetJobs] Response body:")

    for job in (body or {}).get("Jobs", []):
        if job["Name"] == name:
            return job["JobId"]

    return None


def main():
    name = f"bad-command-{uuid.uuid4().hex[:8]}"

    with tempfile.TemporaryDirectory() as directory:
        code_file = Path(directory) / "hello.py"
        code_file.write_text("print('hello')\n")

        manifest = Path(directory) / "job.json"
        manifest.write_text(json.dumps({
            "id": name,
            "app": {
                "id": name,
                "codePath": str(code_file),
                "command": "nonexistent_binary_xyz",
            },
            "resources": {"cpu": 1, "memory": 128},
        }))

        result, output = run_client("submit", str(manifest))

    # Exec fails inside the child after clone, so the request itself succeeds.
    if result.returncode != 0:
        print(f"FAILED: Expected the submission to be accepted.\n{output}")
        sys.exit(1)

    job_id = find_job_id(name)

    if job_id is None:
        print(f"FAILED: Could not find job {name} in the job list.")
        sys.exit(1)

    try:
        time.sleep(1)
        _, output = run_client("logs", job_id)
        logs = extract_response_body(output, "[HttpGetJobLogs] Response body:")

        if logs is None or "nonexistent_binary_xyz" not in logs.get("Stderr", ""):
            print(f"FAILED: Expected the exec error in stderr, got {logs}.")
            sys.exit(1)

    finally:
        run_client("stop", job_id)

    print("PASSED: Bad command was accepted and its exec error is reported in stderr.")


if __name__ == "__main__":
    main()
