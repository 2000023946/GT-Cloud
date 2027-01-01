import time
import unittest

from playground.api.app.app import App


class TestBadCommand(unittest.TestCase):

    def setUp(self):
        self.app = App()

    def test_bad_command_reports_stderr(self):

        workload_name = "bad_command"

        job_spec = {
            "id": workload_name,
            "app": {
                "id": workload_name,
                "codePath": "main.py",
                "command": "nonexistent_binary_xyz",
            },
            "resources": {
                "cpu": 1,
                "memory": 128,
            },
        }

        workload_created = self.app.create_workload(
            workload_name,
            job_spec,
            "print('This should not execute.')\n",
        )

        self.assertTrue(
            workload_created,
            "Failed to create bad-command workload.",
        )

        workload_path = f"/app/workloads/{workload_name}/job.json"

        submit_response = self.app.submit_job(workload_path)

        self.assertFalse(
            submit_response.is_error,
            f"Failed to submit job: {submit_response.message}",
        )

        time.sleep(1)

        list_response = self.app.list_jobs()

        self.assertFalse(
            list_response.is_error,
            f"Failed to retrieve jobs: {list_response.message}",
        )

        self.assertEqual(
            len(list_response.jobs),
            1,
            f"Expected exactly one job, found {len(list_response.jobs)}.",
        )

        job_id = next(iter(list_response.jobs))

        try:
            logs_response = self.app.get_job_logs(job_id)

            self.assertFalse(
                logs_response.is_error,
                f"Failed to retrieve logs: {logs_response.message}",
            )

            self.assertIn(
                "nonexistent_binary_xyz",
                logs_response.stderr,
                "Expected stderr to contain the nonexistent command.",
            )

        finally:
            stop_response = self.app.stop_job(job_id)

            self.assertFalse(
                stop_response.is_error,
                f"Failed to stop job {job_id}: {stop_response.message}",
            )


if __name__ == "__main__":
    unittest.main()