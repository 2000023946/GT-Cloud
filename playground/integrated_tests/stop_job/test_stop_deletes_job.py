import time
import unittest

from playground.api.app.app import App


class TestStopDeletesJob(unittest.TestCase):

    def setUp(self):
        self.app = App()

        self.assertTrue(
            self.app.reset_system(),
            "Failed to reset GT-Cloud."
        )

    def test_stop_deletes_job(self):

        # 1. Create a workload that stays running.
        workload_name = "stop_job_test"

        job_spec = {
            "id": "stop-job-test",
            "app": {
                "id": "stop-job-test",
                "command": "python3 hello.py",
                "codePath": "hello.py",
            },
            "resources": {
                "cpu": 1,
                "memory": 128,
            },
        }

        workload_created = self.app.create_workload(
            workload_name,
            job_spec,
            "import time\ntime.sleep(120)\n",
        )

        self.assertTrue(
            workload_created,
            "Failed to create workload."
        )

        # 2. Submit workload.
        response = self.app.submit_job(
            f"/app/workloads/{workload_name}/job.json"
        )

        self.assertFalse(
            response.is_error,
            f"Failed to submit workload: {response.message}"
        )

        time.sleep(2)

        # 3. Identify the submitted job.
        response = self.app.list_jobs()

        self.assertFalse(
            response.is_error,
            f"Failed to list jobs: {response.message}"
        )

        self.assertEqual(
            len(response.jobs),
            1,
            "Expected exactly one job after system reset and submission."
        )

        job_id = response.jobs[0]

        try:
            # 4. Stop the running job.
            response = self.app.stop_job(job_id)

            self.assertFalse(
                response.is_error,
                f"Failed to stop job {job_id}: {response.message}"
            )

            # 5. Verify deletion.
            response = self.app.list_jobs()

            self.assertFalse(
                response.is_error,
                f"Failed to verify deletion: {response.message}"
            )

            self.assertNotIn(
                job_id,
                set(response.jobs),
                f"Job {job_id} still exists after stopping."
            )

        finally:
            # Cleanup if the test failed before stopping the job.
            response = self.app.list_jobs()

            if not response.is_error and job_id in set(response.jobs):
                self.app.stop_job(job_id)


if __name__ == "__main__":
    unittest.main()