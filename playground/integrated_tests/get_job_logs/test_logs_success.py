
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path


TEST_DIR = Path(__file__).resolve().parent
REPO_ROOT = TEST_DIR.parents[2]
PLAYGROUND_DIR = REPO_ROOT / "playground"
CLIENT_DIR = REPO_ROOT / "client"

WORKLOADS = {
    "hello-python": PLAYGROUND_DIR / "workloads" / "hello_python",
    "loop": PLAYGROUND_DIR / "workloads" / "loop",
    "failing-python": PLAYGROUND_DIR / "workloads" / "fail_python",
}

WAIT_BEFORE_GETTING_LOGS = 10

EXPECTED_OUTPUT = {
    "hello-python": "Hello from GT-Cloud!",
    "loop": "Hello from the GT-Cloud Math Workload!",
    "failing-python": "Intentional test failure",
}


def run_command(command, description, expected_failure=False):
    result = subprocess.run(
        command,
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
        check=False,
    )

    output = result.stdout + result.stderr

    if expected_failure:
        return result, output

    if result.returncode != 0:
        raise RuntimeError(
            f"{description} failed with exit code "
            f"{result.returncode}.\n{output}"
        )

    return result, output


def parse_response(output, marker):
    position = output.find(marker)

    if position == -1:
        raise RuntimeError(
            f"Could not find response marker: {marker}"
        )

    json_start = output.find("{", position + len(marker))

    if json_start == -1:
        raise RuntimeError("Could not find response JSON.")

    response, _ = json.JSONDecoder().raw_decode(
        output[json_start:]
    )

    return response


def get_jobs():
    _, output = run_command(
        ["npm", "start", "--", "list"],
        "GET JOBS",
    )

    response = parse_response(
        output,
        "[HttpGetJobs] Response body:",
    )

    if response.get("IsError") is not False:
        raise RuntimeError(f"GET JOBS failed: {response}")

    if "Jobs" not in response:
        raise RuntimeError(
            f"GET JOBS response does not contain Jobs: {response}"
        )

    return response["Jobs"]


def submit_workload(workload_directory, temp_directory):
    manifest_path = workload_directory / "job.json"

    if not manifest_path.is_file():
        raise FileNotFoundError(manifest_path)

    with manifest_path.open("r", encoding="utf-8") as file:
        manifest = json.load(file)

    code_path = Path(manifest["app"]["codePath"])
    actual_code_file = workload_directory / code_path.name

    if not actual_code_file.is_file():
        raise FileNotFoundError(actual_code_file)

    manifest["app"]["codePath"] = str(actual_code_file.resolve())

    temporary_manifest = (
        Path(temp_directory) / f"{workload_directory.name}_job.json"
    )

    with temporary_manifest.open("w", encoding="utf-8") as file:
        json.dump(manifest, file, indent=4)

    _, output = run_command(
        [
            "npm",
            "start",
            "--",
            "submit",
            str(temporary_manifest),
        ],
        f"SUBMIT {workload_directory.name}",
    )

    response = parse_response(output, "Submitted job:")

    if response.get("IsError") is not False:
        raise RuntimeError(
            f"Job submission failed for "
            f"{workload_directory.name}: {response}"
        )

    print(f"SUBMITTED: {workload_directory.name}")


def identify_submitted_jobs(previous_ids):
    current_jobs = get_jobs()

    new_jobs = [
        job
        for job in current_jobs
        if job["JobId"] not in previous_ids
    ]

    submitted_jobs = {}

    for job in new_jobs:
        name = job.get("Name")
        job_id = job.get("JobId")

        if name in WORKLOADS and job_id:
            submitted_jobs[name] = job_id

    missing = set(WORKLOADS.keys()) - set(submitted_jobs.keys())

    if missing:
        raise RuntimeError(
            f"Could not identify all submitted workloads. "
            f"Missing: {sorted(missing)}. "
            f"New jobs: {new_jobs}"
        )

    return submitted_jobs


def get_job_logs(job_id):
    _, output = run_command(
        ["npm", "start", "--", "logs", job_id],
        f"GET JOB LOGS {job_id}",
    )

    response = parse_response(
        output,
        "[HttpGetJobLogs] Response body:",
    )

    if response.get("IsError") is not False:
        raise RuntimeError(
            f"GET JOB LOGS failed for {job_id}: {response}"
        )

    return response.get("Stdout", ""), response.get("Stderr", "")


def verify_job_logs(name, job_id):
    stdout, stderr = get_job_logs(job_id)

    expected_output = EXPECTED_OUTPUT[name]

    combined_logs = stdout + stderr

    if expected_output not in combined_logs:
        raise RuntimeError(
            f"Expected output was not found in logs for {name}. "
            f"Expected: {expected_output}. "
            f"Stdout: {stdout}. Stderr: {stderr}"
        )

    print(f"LOGS RETRIEVED: {name}")
    print(f"VERIFIED OUTPUT: {expected_output}")


def main():
    try:
        with tempfile.TemporaryDirectory() as temp_directory:

            # 1. Capture existing jobs.
            previous_jobs = get_jobs()

            previous_ids = {
                job["JobId"] for job in previous_jobs
            }

            # 2. Submit all three workloads.
            for workload_directory in WORKLOADS.values():
                submit_workload(
                    workload_directory,
                    temp_directory,
                )

            # 3. Identify all submitted jobs.
            submitted_jobs = identify_submitted_jobs(previous_ids)

            print("\nIDENTIFIED JOBS")

            for name, job_id in submitted_jobs.items():
                print(f"{name}: {job_id}")

            # 4. Wait for workloads to execute and generate logs.
            print(
                f"\nWAITING {WAIT_BEFORE_GETTING_LOGS} SECONDS "
                "FOR WORKLOADS TO GENERATE LOGS..."
            )

            time.sleep(WAIT_BEFORE_GETTING_LOGS)

            # 5. Retrieve and verify logs for all three jobs.
            print("\nVERIFYING JOB LOGS")

            for name, job_id in submitted_jobs.items():
                verify_job_logs(name, job_id)

        # 6. Final test results.
        print("\n============================================================")
        print("TEST RESULT")
        print("============================================================")
        print("SUBMIT THREE WORKLOADS: PASSED")
        print("IDENTIFY ALL THREE JOBS: PASSED")
        print("WAIT FOR WORKLOAD EXECUTION: PASSED")
        print("RETRIEVE ALL THREE JOB LOGS: PASSED")
        print("VERIFY ALL THREE LOG OUTPUTS: PASSED")
        print("\nGET JOB LOGS SUCCESS INTEGRATION TEST PASSED.")

    except Exception as error:
        print(
            f"\nINTEGRATION TEST FAILED: {error}",
            flush=True,
        )
        sys.exit(1)


if __name__ == "__main__":
    main()
