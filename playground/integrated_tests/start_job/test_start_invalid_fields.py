
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent.parent.parent
CLIENT_DIR = ROOT / "client"

# Each case: name, app overrides, resource overrides, expected message.
CASES = [
    ("empty name", {"id": ""}, {}, "Name cannot be empty"),
    ("empty command", {"command": ""}, {}, "Start Command cannot be empty"),
    ("zero cpu", {}, {"cpu": 0}, "CPU count must be greater than 0"),
    ("cpu above maximum", {}, {"cpu": 99}, "CPU count exceeds maximum allowed CPU"),
    ("negative memory", {}, {"memory": -1}, "Memory usage must be greater than 0"),
    ("memory above maximum", {}, {"memory": 999999}, "Memory usage exceeds maximum allowed memory"),
    ("non-integer cpu", {}, {"cpu": "two"}, "cpu_resource must be an integer"),
    ("non-integer memory", {}, {"memory": "lots"}, "memory_resource must be an integer"),
]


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


def create_job(code_file, app_overrides, resource_overrides):
    app = {
        "id": "invalid-fields",
        "codePath": str(code_file),
        "command": "python3 hello.py",
    }
    app.update(app_overrides)

    resources = {"cpu": 1, "memory": 128}
    resources.update(resource_overrides)

    return {"id": "invalid-fields", "app": app, "resources": resources}


def main():
    failures = []

    with tempfile.TemporaryDirectory() as directory:
        code_file = Path(directory) / "hello.py"
        code_file.write_text("print('hello')\n")

        for name, app_overrides, resource_overrides, message in CASES:
            job = create_job(code_file, app_overrides, resource_overrides)
            result, output = run_submit_job(job)
            status_code = extract_status_code(output)

            if result.returncode == 0:
                failures.append(f"{name}: expected the request to fail")
            elif status_code != 400:
                failures.append(f"{name}: expected HTTP 400, received HTTP {status_code}")
            elif message not in output:
                failures.append(f"{name}: expected message {message!r}")
            else:
                print(f"PASSED: {name} returned HTTP 400.")

    if failures:
        for failure in failures:
            print(f"FAILED: {failure}")
        sys.exit(1)


if __name__ == "__main__":
    main()
