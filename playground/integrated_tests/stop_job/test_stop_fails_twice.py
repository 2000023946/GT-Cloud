import unittest

from playground.api.app.app import App


class TestStopDeletedJob(unittest.TestCase):

    def setUp(self):
        self.app = App()

    def test_stop_deleted_job(self):

        workload_name = "stop_deleted_job"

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

        workload_created = self.app.create_workload(
            workload_name,
            job_spec,
            "print('Hello from GT-Cloud!')\n",
        )

        self.assertTrue(
            workload_created,
            "Failed to create workload.",
        )

        workload_path = f"/app/workloads/{workload_name}/job.json"

        # 1. Submit the job.
        response = self.app.submit_job(workload_path)

        self.assertFalse(
            response.is_error,
            f"Failed to submit job: {response.message}",
        )

        # 2. Identify the submitted job.
        response = self.app.list_jobs()

        self.assertFalse(
            response.is_error,
            f"Failed to retrieve jobs: {response.message}",
        )

        self.assertEqual(
            len(response.jobs),
            1,
            f"Expected one job after submission, found {len(response.jobs)}.",
        )

        job_id = next(iter(response.jobs))

        # 3. Stop the job.
        response = self.app.stop_job(job_id)

        self.assertFalse(
            response.is_error,
            f"Failed to stop job {job_id}: {response.message}",
        )

        self.assertTrue(response.is_success)

        # 4. Verify that the job was deleted.
        response = self.app.list_jobs()

        self.assertFalse(
            response.is_error,
            f"Failed to retrieve jobs: {response.message}",
        )

        self.assertNotIn(
            job_id,
            response.jobs,
            f"Job {job_id} still exists after stopping.",
        )

        # 5. Attempt to stop the deleted job again.
        response = self.app.stop_job(job_id)

        self.assertTrue(
            response.is_error,
            "Expected stopping an already deleted job to fail.",
        )

        self.assertEqual(
            response.status_code,
            404,
            f"Expected HTTP 404, received HTTP {response.status_code}. "
            f"Message: {response.message}",
        )


if __name__ == "__main__":
    unittest.main()