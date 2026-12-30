
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path


TEST_DIR = Path(__file__).resolve().parent
REPO_ROOT = TEST_DIR.parents[2]
PLAYGROUND_DIR = REPO_ROOT / "playground"
CLIENT_DIR = REPO_ROOT / "client"

JOB_DIRECTORY = PLAYGROUND_DIR / "workloads" / "hello_python"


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


def start_job(temp_directory):
    manifest_path = JOB_DIRECTORY / "job.json"

    if not manifest_path.is_file():
        raise FileNotFoundError(manifest_path)

    with manifest_path.open("r", encoding="utf-8") as file:
        manifest = json.load(file)

    code_path = Path(manifest["app"]["codePath"])
    actual_code_file = JOB_DIRECTORY / code_path.name

    if not actual_code_file.is_file():
        raise FileNotFoundError(actual_code_file)

    manifest["app"]["codePath"] = str(actual_code_file.resolve())

    temporary_manifest = Path(temp_directory) / "job.json"

    with temporary_manifest.open("w", encoding="utf-8") as file:
        json.dump(manifest, file, indent=4)

    previous_jobs = get_jobs()

    previous_ids = {
        job["JobId"] for job in previous_jobs
    }

    _, output = run_command(
        [
            "npm",
            "start",
            "--",
            "submit",
            str(temporary_manifest),
        ],
        "START JOB",
    )

    response = parse_response(output, "Submitted job:")

    if response.get("IsError") is not False:
        raise RuntimeError(
            f"Job submission failed: {response}"
        )

    current_jobs = get_jobs()

    new_jobs = [
        job
        for job in current_jobs
        if job["JobId"] not in previous_ids
    ]

    if len(new_jobs) != 1:
        raise RuntimeError(
            f"Expected one newly created job, found {len(new_jobs)}: "
            f"{new_jobs}"
        )

    return new_jobs[0]["JobId"]


def stop_job(job_id):
    _, output = run_command(
        ["npm", "start", "--", "stop", job_id],
        "STOP JOB",
    )

    if "Failed to stop job" in output:
        raise RuntimeError(
            f"Unexpected stop failure: {output}"
        )


def verify_job_deleted(job_id):
    remaining_jobs = get_jobs()

    for job in remaining_jobs:
        if job["JobId"] == job_id:
            raise RuntimeError(
                f"Job {job_id} still exists after stopping it."
            )


def get_logs_deleted_job(job_id):
    result, output = run_command(
        ["npm", "start", "--", "logs", job_id],
        "GET LOGS FOR DELETED JOB",
        expected_failure=True,
    )

    match = re.search(
        r"Failed to fetch logs for job .*? \((\d{3})\):",
        output,
    )

    if match is None:
        raise RuntimeError(
            "Could not determine HTTP status code when "
            f"retrieving logs for deleted job.\n{output}"
        )

    status_code = int(match.group(1))

    if status_code != 404:
        raise RuntimeError(
            f"Expected HTTP 404 when retrieving logs for "
            f"deleted job, received HTTP {status_code}.\n{output}"
        )

    if result.returncode == 0:
        raise RuntimeError(
            "Expected the Get Job Logs command to fail, "
            "but it exited successfully."
        )

    response = parse_response(
        output,
        "[HttpGetJobLogs] Response body:",
    )

    if response.get("IsError") is not True:
        raise RuntimeError(
            f"Expected an error response, received: {response}"
        )

    if response.get("ErrorType") != "JOB_NOT_FOUND":
        raise RuntimeError(
            f"Expected JOB_NOT_FOUND, received: {response}"
        )

    return status_code


def main():
    try:
        with tempfile.TemporaryDirectory() as temp_directory:

            # 1. Create a job and discover its actual ID.
            job_id = start_job(temp_directory)

            print(f"CREATED JOB: {job_id}")

            # 2. Delete the job.
            stop_job(job_id)

            print(f"STOPPED JOB: {job_id}")

            # 3. Verify that it no longer appears in Get Jobs.
            verify_job_deleted(job_id)

            print(f"VERIFIED DELETED: {job_id}")

            # 4. Attempt to retrieve logs for the deleted job.
            status_code = get_logs_deleted_job(job_id)

        print("\n============================================================")
        print("TEST RESULT")
        print("============================================================")
        print("CREATE JOB: PASSED")
        print("STOP JOB: PASSED")
        print("VERIFY DELETION: PASSED")
        print(f"GET LOGS RETURNS HTTP {status_code}: PASSED")
        print("VERIFY JOB_NOT_FOUND ERROR: PASSED")
        print("\nGET LOGS FOR DELETED JOB INTEGRATION TEST PASSED.")

    except Exception as error:
        print(
            f"\nINTEGRATION TEST FAILED: {error}",
            flush=True,
        )
        sys.exit(1)


if __name__ == "__main__":
    main()
