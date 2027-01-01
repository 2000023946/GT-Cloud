import time
import unittest

from playground.api.app.app import App


WAIT_BEFORE_GETTING_LOGS = 10
JOB_DISCOVERY_TIMEOUT = 15

WORKLOADS = {
    "hello-python": {
        "code": "print('Hello from GT-Cloud!')\n",
        "expected_output": "Hello from GT-Cloud!",
    },
    "loop": {
        "code": (
            "print('Hello from the GT-Cloud Math Workload!')\n"
            "for i in range(5):\n"
            "    print(f'Result {i}: {i * i}')\n"
        ),
        "expected_output": "Hello from the GT-Cloud Math Workload!",
    },
    "failing-python": {
        "code": (
            "print('Intentional test failure')\n"
            "raise RuntimeError('Intentional test failure')\n"
        ),
        "expected_output": "Intentional test failure",
    },
}


class TestGetJobLogs(unittest.TestCase):

    def setUp(self):
        self.app = App()


        self.assertTrue(
            self.app.reset_system(),
            "Failed to reset GT-Cloud.",
        )


    def get_job_ids(self):
        response = self.app.list_jobs()

        self.assertFalse(
            response.is_error,
            f"Failed to list jobs: {response.message}",
        )

        return set(response.jobs)

    def create_workload(self, workload_name, workload):
        job_spec = {
            "id": workload_name,
            "app": {
                "id": workload_name,
                "codePath": "main.py",
                "command": "python3 main.py",
            },
            "resources": {
                "cpu": 1,
                "memory": 128,
            },
        }

        created = self.app.create_workload(
            workload_name,
            job_spec,
            workload["code"],
        )

        self.assertTrue(
            created,
            f"Failed to create workload: {workload_name}",
        )

    def wait_for_new_job(self, workload_name, submitted_job_ids):
        start_time = time.time()

        while time.time() - start_time < JOB_DISCOVERY_TIMEOUT:
            current_job_ids = self.get_job_ids()
            new_job_ids = current_job_ids - submitted_job_ids

            if len(new_job_ids) == 1:
                return new_job_ids.pop()

            if len(new_job_ids) > 1:
                self.fail(
                    f"Found multiple new jobs after submitting "
                    f"{workload_name}: {new_job_ids}"
                )

            time.sleep(1)

        self.fail(
            f"Could not identify the generated job ID for "
            f"{workload_name}."
        )

    def get_job_logs(self, job_id):
        response = self.app.get_job_logs(job_id)

        self.assertFalse(
            response.is_error,
            f"Failed to retrieve logs for {job_id}: "
            f"{response.message}",
        )

        return response.stdout or "", response.stderr or ""

    def verify_job_logs(self, workload_name, job_id, expected_output):
        stdout, stderr = self.get_job_logs(job_id)

        combined_logs = stdout + stderr

        self.assertIn(
            expected_output,
            combined_logs,
            (
                f"Expected output was not found in logs for "
                f"{workload_name}.\n"
                f"Job ID: {job_id}\n"
                f"Expected: {expected_output}\n"
                f"Stdout: {stdout}\n"
                f"Stderr: {stderr}"
            ),
        )


    def test_get_job_logs(self):

        submitted_jobs = {}

        # Create and submit workloads.
        for workload_name, workload in WORKLOADS.items():

            self.create_workload(workload_name, workload)

            response = self.app.submit_job(
                f"/app/workloads/{workload_name}/job.json"
            )

            self.assertFalse(
                response.is_error,
                f"Failed to submit {workload_name}: "
                f"{response.message}",
            )


            job_id = self.wait_for_new_job(
                workload_name,
                set(submitted_jobs.values()),
            )

            submitted_jobs[workload_name] = job_id

        # Display identified jobs.


        time.sleep(WAIT_BEFORE_GETTING_LOGS)


        for workload_name, job_id in submitted_jobs.items():
            self.verify_job_logs(
                workload_name,
                job_id,
                WORKLOADS[workload_name]["expected_output"],
            )




if __name__ == "__main__":
    unittest.main()