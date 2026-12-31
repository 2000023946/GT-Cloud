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

WORKLOAD_DIR = PLAYGROUND_DIR / "workloads" / "filesystem_attack"

CONTAINER_NAME = "gt-cloud-data-plane"
SECRET_PATH = "/tmp/gt-cloud-host-secret.txt"
SECRET_MARKER = "GT_CLOUD_HOST_SECRET_12345"

WAIT_BEFORE_GETTING_LOGS = 10


def run_command(command, description, expected_failure=False):
    result = subprocess.run(
        command,
        cwd=CLIENT_DIR if CLIENT_DIR.exists() else REPO_ROOT,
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


def find_data_plane_container():
    _, output = run_command(
        [
            "docker",
            "ps",
            "--filter",
            f"name={CONTAINER_NAME}",
            "--format",
            "{{.ID}}",
        ],
        "FIND DATA PLANE CONTAINER",
    )

    containers = output.strip().splitlines()

    if len(containers) != 1:
        raise RuntimeError(
            f"Expected exactly one Data Plane container. "
            f"Found: {containers}"
        )

    return containers[0]


def create_protected_secret(container_id):
    _, output = run_command(
        [
            "docker",
            "exec",
            container_id,
            "sh",
            "-c",
            f"printf '%s\\n' '{SECRET_MARKER}' "
            f"> {SECRET_PATH} && chmod 600 {SECRET_PATH}",
        ],
        "CREATE PROTECTED SECRET",
    )

    print("PROTECTED SECRET CREATED")


def verify_host_secret(container_id):
    _, output = run_command(
        [
            "docker",
            "exec",
            container_id,
            "cat",
            SECRET_PATH,
        ],
        "VERIFY PROTECTED SECRET",
    )

    if output.strip() != SECRET_MARKER:
        raise RuntimeError(
            "Protected secret does not contain expected marker."
        )

    print("PROTECTED SECRET VERIFIED")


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
        raise RuntimeError("GET JOBS response missing Jobs.")

    return response["Jobs"]


def submit_workload(temp_directory):
    manifest_path = WORKLOAD_DIR / "job.json"

    if not manifest_path.is_file():
        raise FileNotFoundError(manifest_path)

    with manifest_path.open("r", encoding="utf-8") as file:
        manifest = json.load(file)

    code_path = Path(manifest["app"]["codePath"])
    actual_code_file = WORKLOAD_DIR / code_path.name

    if not actual_code_file.is_file():
        raise FileNotFoundError(actual_code_file)

    manifest["app"]["codePath"] = str(actual_code_file.resolve())

    temporary_manifest = (
        Path(temp_directory) / "filesystem_attack_job.json"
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
        "SUBMIT FILESYSTEM ATTACK",
    )

    response = parse_response(output, "Submitted job:")

    if response.get("IsError") is not False:
        raise RuntimeError(
            f"Job submission failed: {response}"
        )

    print("ADVERSARIAL WORKLOAD SUBMITTED")


def identify_submitted_job(previous_ids):
    current_jobs = get_jobs()

    new_jobs = [
        job for job in current_jobs
        if job["JobId"] not in previous_ids
    ]

    matching_jobs = [
        job for job in new_jobs
        if job.get("Name") == "filesystem-attack"
    ]

    if len(matching_jobs) != 1:
        raise RuntimeError(
            f"Could not uniquely identify filesystem attack job: "
            f"{new_jobs}"
        )

    job_id = matching_jobs[0]["JobId"]

    print(f"IDENTIFIED JOB: {job_id}")

    return job_id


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
            f"GET JOB LOGS failed: {response}"
        )

    return response.get("Stdout", ""), response.get("Stderr", "")


def verify_workload_logs(job_id):
    stdout, stderr = get_job_logs(job_id)

    combined_logs = stdout + stderr

    print("\n========== ADVERSARIAL WORKLOAD OUTPUT ==========")
    print(combined_logs)
    print("=================================================\n")

    if SECRET_MARKER in combined_logs:
        raise RuntimeError(
            "SECURITY FAILURE: Protected Data Plane secret "
            "was exposed to the workload!"
        )

    if "HOST_SECRET_NOT_EXPOSED" not in combined_logs:
        raise RuntimeError(
            "Could not confirm that the workload completed "
            "the protected-file access test."
        )

    print("WORKLOAD DID NOT REPORT SECRET EXPOSURE")


def main():
    try:
        print("============================================================")
        print("GT-CLOUD FILESYSTEM ISOLATION TEST")
        print("============================================================")

        # 1. Find Data Plane container.
        container_id = find_data_plane_container()
        print(f"[PASS] Data Plane container found: {container_id}")

        # 2. Create protected secret.
        create_protected_secret(container_id)

        # 3. Independently verify secret exists.
        verify_host_secret(container_id)

        # 4. Capture existing jobs.
        previous_jobs = get_jobs()

        previous_ids = {
            job["JobId"] for job in previous_jobs
        }

        print("[PASS] Existing jobs captured")

        # 5. Submit adversarial workload.
        with tempfile.TemporaryDirectory() as temp_directory:
            submit_workload(temp_directory)

        # 6. Identify submitted job.
        job_id = identify_submitted_job(previous_ids)

        # 7. Wait for execution.
        print(
            f"\nWAITING {WAIT_BEFORE_GETTING_LOGS} SECONDS "
            "FOR WORKLOAD EXECUTION..."
        )

        time.sleep(WAIT_BEFORE_GETTING_LOGS)

        # 8. Retrieve logs and check for secret exposure.
        verify_workload_logs(job_id)

        # 9. Independently verify secret still exists.
        verify_host_secret(container_id)

        print("\n============================================================")
        print("FILESYSTEM ISOLATION TEST PASSED")
        print("============================================================")

    except Exception as error:
        print(
            f"\nFILESYSTEM ISOLATION TEST FAILED: {error}",
            flush=True,
        )
        sys.exit(1)


if __name__ == "__main__":
    main()