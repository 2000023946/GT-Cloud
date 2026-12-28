
import os
import requests

CONTROL_PLANE_URL = os.getenv("GTCLOUD_API_URL", "http://localhost:8080")


def test_stop_empty_job_id():
    print("\n========== INTEGRATION TEST: STOP JOB WITH EMPTY ID ==========")

    response = requests.delete(f"{CONTROL_PLANE_URL}/jobs/")

    if response.status_code != 400:
        print(
            f"FAILED: Expected HTTP 400, "
            f"but received HTTP {response.status_code}."
        )
        print(f"Response: {response.text}")
        return False

    print("PASSED: Stopping a job with an empty ID returned HTTP 400.")
    return True


if __name__ == "__main__":
    success = test_stop_empty_job_id()

    if not success:
        exit(1)
