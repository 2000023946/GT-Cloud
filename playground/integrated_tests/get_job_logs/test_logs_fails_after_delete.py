import unittest

from playground.api.app.app import App


class TestGetLogsDeletedJob(unittest.TestCase):

    def setUp(self):
        self.app = App()

    def test_get_logs_deleted_job(self):

        workload_name = "get_logs_deleted_job"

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

        # 1. Submit the workload.
        submit_response = self.app.submit_job(workload_path)

        self.assertFalse(
            submit_response.is_error,
            f"Failed to submit job: {submit_response.message}",
        )

        # 2. Discover the submitted job ID.
        jobs_response = self.app.list_jobs()

        self.assertFalse(
            jobs_response.is_error,
            f"Failed to retrieve jobs: {jobs_response.message}",
        )

        self.assertEqual(
            len(jobs_response.jobs),
            1,
            f"Expected exactly one job, found: {jobs_response.jobs}",
        )

        job_id = next(iter(jobs_response.jobs))

        # 3. Stop the job.
        stop_response = self.app.stop_job(job_id)

        self.assertFalse(
            stop_response.is_error,
            f"Failed to stop job {job_id}: {stop_response.message}",
        )

        # 4. Verify the job no longer appears in the job list.
        remaining_jobs = self.app.list_jobs()

        self.assertFalse(
            remaining_jobs.is_error,
            f"Failed to retrieve jobs: {remaining_jobs.message}",
        )

        self.assertNotIn(
            job_id,
            remaining_jobs.jobs,
            f"Job {job_id} still exists after stopping it.",
        )

        # 5. Attempt to retrieve logs for the deleted job.
        logs_response = self.app.get_job_logs(job_id)

        self.assertTrue(
            logs_response.is_error,
            "Expected an error when retrieving logs for a deleted job.",
        )

        self.assertEqual(
            logs_response.status_code,
            404,
            f"Expected HTTP 404, received {logs_response.status_code}.",
        )

        self.assertEqual(
            logs_response.error_type,
            "JOB_NOT_FOUND",
            f"Expected JOB_NOT_FOUND, received {logs_response.error_type}.",
        )


if __name__ == "__main__":
    unittest.main()