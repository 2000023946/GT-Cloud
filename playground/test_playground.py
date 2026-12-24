
import json
import subprocess
import sys
import tempfile
from pathlib import Path


PLAYGROUND_DIR = Path(__file__).resolve().parent
ROOT = PLAYGROUND_DIR.parent
CLIENT_DIR = ROOT / "client"
PYTHON = sys.executable

JOBS = [
    "workloads/hello_python",
    "workloads/loop",
]


def print_section(title):
    print(f"\n{'=' * 60}")
    print(title)
    print("=" * 60, flush=True)


def run_command(command, cwd, description):
    print_section(description)
    print("Running:", " ".join(map(str, command)), flush=True)

    result = subprocess.run(
        command,
        cwd=cwd,
        capture_output=True,
        text=True,
    )

    if result.stdout:
        print(result.stdout, flush=True)

    if result.stderr:
        print(result.stderr, file=sys.stderr, flush=True)

    if result.returncode != 0:
        raise RuntimeError(
            f"{description} failed with exit code {result.returncode}"
        )

    return result.stdout


def parse_response(output, marker):
    position = output.find(marker)

    if position == -1:
        raise RuntimeError(f"Could not find response marker: {marker}")

    json_start = output.find("{", position + len(marker))

    if json_start == -1:
        raise RuntimeError("Could not find response JSON.")

    response, _ = json.JSONDecoder().raw_decode(output[json_start:])
    return response


def get_jobs():
    output = run_command(
        ["npm", "start", "--", "list"],
        CLIENT_DIR,
        "GET JOBS",
    )

    response = parse_response(
        output,
        "[HttpGetJobs] Response body:",
    )

    if response.get("IsError") is not False:
        raise RuntimeError(f"GET JOBS failed: {response}")

    return response.get("Jobs", [])


def start_job(job_directory, temp_directory):
    job_dir = PLAYGROUND_DIR / job_directory
    manifest_path = job_dir / "job.json"

    with manifest_path.open("r", encoding="utf-8") as file:
        manifest = json.load(file)

    app_name = manifest["app"]["id"]

    code_path = Path(manifest["app"]["codePath"])
    actual_code_file = job_dir / code_path.name

    if not actual_code_file.is_file():
        raise FileNotFoundError(actual_code_file)

    # Resolve the workload path in the temporary manifest.
    manifest["app"]["codePath"] = str(actual_code_file.resolve())

    temporary_manifest = Path(temp_directory) / (
        job_dir.name + "_job.json"
    )

    with temporary_manifest.open("w", encoding="utf-8") as file:
        json.dump(manifest, file, indent=4)

    # Record existing IDs before submitting.
    previous_jobs = get_jobs()
    previous_ids = {
        job["JobId"] for job in previous_jobs
    }

    output = run_command(
        ["npm", "start", "--", "submit", str(temporary_manifest)],
        CLIENT_DIR,
        f"START JOB: {job_directory}",
    )

    response = parse_response(output, "Submitted job:")

    if response.get("IsError") is not False:
        raise RuntimeError(
            f"Job submission failed: {response}"
        )

    print("SUBMISSION RESPONSE: SUCCESS", flush=True)

    # Discover the actual ID assigned by the control plane.
    current_jobs = get_jobs()

    new_jobs = [
        job
        for job in current_jobs
        if job["JobId"] not in previous_ids
        and job["Name"] == app_name
    ]

    if len(new_jobs) != 1:
        raise RuntimeError(
            f"Expected one new job named {app_name}, "
            f"but found {len(new_jobs)}: {new_jobs}"
        )

    actual_job_id = new_jobs[0]["JobId"]

    print(f"\nSTARTED: {app_name}")
    print(f"ACTUAL JOB ID: {actual_job_id}", flush=True)

    return actual_job_id


def run_playground_script(script, *args):
    return run_command(
        [PYTHON, str(PLAYGROUND_DIR / script), *args],
        PLAYGROUND_DIR,
        script,
    )


def main():
    job_ids = []
    active_job_ids = []
    failures = []

    print_section("GT-CLOUD PLAYGROUND END-TO-END TEST")

    with tempfile.TemporaryDirectory() as temp_directory:

        try:
            # 1. Start both workloads and discover their actual IDs.
            for job_directory in JOBS:
                try:
                    job_id = start_job(job_directory, temp_directory)

                    job_ids.append(job_id)
                    active_job_ids.append(job_id)

                except Exception as error:
                    failures.append(f"START {job_directory}: {error}")
                    print(f"FAILED: {error}", flush=True)

            # 2. Retrieve resources and logs for each actual job ID.
            for job_id in job_ids:
                for script, operation in [
                    ("get_job_resources.py", "GET JOB RESOURCES"),
                    ("get_job_logs.py", "GET JOB LOGS"),
                ]:
                    try:
                        run_playground_script(script, job_id)
                        print(
                            f"{operation} ({job_id}): PASSED",
                            flush=True,
                        )

                    except Exception as error:
                        failures.append(
                            f"{operation} ({job_id}): {error}"
                        )
                        print(
                            f"{operation} FAILED: {error}",
                            flush=True,
                        )

        finally:
            # 3. Stop every successfully started job.
            for job_id in active_job_ids.copy():
                try:
                    run_playground_script("stop_job.py", job_id)

                    active_job_ids.remove(job_id)

                    print(
                        f"STOP JOB ({job_id}): PASSED",
                        flush=True,
                    )

                except Exception as error:
                    failures.append(f"STOP JOB ({job_id}): {error}")
                    print(
                        f"STOP JOB FAILED ({job_id}): {error}",
                        flush=True,
                    )

    # 4. Verify the jobs listing endpoint still works.
    try:
        get_jobs()
        print("FINAL GET JOBS: PASSED", flush=True)

    except Exception as error:
        failures.append(f"FINAL GET JOBS: {error}")

    # 5. Final summary.
    print_section("END-TO-END TEST SUMMARY")

    print(f"Jobs successfully started: {len(job_ids)}")

    for job_id in job_ids:
        print(f"  - {job_id}")

    if failures:
        print(f"\nFAILED CHECKS: {len(failures)}")

        for failure in failures:
            print(f"  [FAIL] {failure}")

        if active_job_ids:
            print("\nWARNING: Jobs not successfully stopped:")
            for job_id in active_job_ids:
                print(f"  - {job_id}")

        print("\nGT-CLOUD END-TO-END TEST FAILED.")
        sys.exit(1)

    print("\nALL CHECKS PASSED.")
    print("GT-CLOUD END-TO-END TEST PASSED.")


if __name__ == "__main__":
    main()
