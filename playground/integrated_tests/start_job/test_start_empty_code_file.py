
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent.parent.parent
CLIENT_DIR = ROOT / "client"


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


def main():
    with tempfile.TemporaryDirectory() as directory:
        code_file = Path(directory) / "empty.py"
        code_file.write_text("")

        job = {
            "id": "empty-code-file",
            "app": {
                "id": "empty-code-file",
                "codePath": str(code_file),
                "command": "python3 empty.py",
            },
            "resources": {"cpu": 1, "memory": 128},
        }

        result, output = run_submit_job(job)

    status_code = extract_status_code(output)

    if result.returncode == 0:
        print("FAILED: Expected submitting an empty code file to fail.")
        sys.exit(1)

    if status_code != 400:
        print(f"FAILED: Expected HTTP 400, but received HTTP {status_code}.")
        sys.exit(1)

    if "Code File cannot be empty" not in output:
        print("FAILED: Expected the empty code file error message.")
        sys.exit(1)

    print(f"PASSED: Empty code file returned HTTP {status_code}.")


if __name__ == "__main__":
    main()
