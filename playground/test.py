import time
import unittest

from playground.api.app.app import App


class TestResetSystem(unittest.TestCase):

    def setUp(self):
        self.app = App()

        self.assertTrue(
            self.app.reset_system(),
            "Failed to reset GT-Cloud before test."
        )

    def create_and_submit_job(self, workload_name: str) -> str:
        job_spec = {
            "id": workload_name,
            "app": {
                "id": workload_name,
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
            f"Failed to create workload {workload_name}."
        )

        response = self.app.submit_job(
            f"/app/workloads/{workload_name}/job.json"
        )

        self.assertFalse(
            response.is_error,
            f"Failed to submit {workload_name}: {response.message}"
        )

        return workload_name

    def test_reset_clears_jobs_and_allows_new_submissions(self):

        try:
            # 1. Create and submit three jobs.
            for i in range(1, 4):
                self.create_and_submit_job(f"reset_test_job_{i}")

            time.sleep(2)

            # 2. Verify all three jobs exist.
            response = self.app.list_jobs()

            self.assertFalse(
                response.is_error,
                f"Failed to list jobs: {response.message}"
            )

            self.assertEqual(
                len(response.jobs),
                3,
                f"Expected 3 jobs before reset, found {len(response.jobs)}."
            )

            print("\nSuccessfully created 3 jobs.")

            # 3. Reset the system.
            reset_success = self.app.reset_system()

            self.assertTrue(
                reset_success,
                "Failed to reset GT-Cloud."
            )

            print("Successfully reset the system.")

            # 4. Verify all jobs were removed.
            response = self.app.list_jobs()

            self.assertFalse(
                response.is_error,
                f"Failed to list jobs after reset: {response.message}"
            )

            self.assertEqual(
                len(response.jobs),
                0,
                f"Expected 0 jobs after reset, found {len(response.jobs)}."
            )

            print("Verified that all jobs were removed.")

            # 5. Create and submit one new job after reset.
            self.create_and_submit_job("reset_test_job_after_reset")

            time.sleep(2)

            # 6. Verify the new job works.
            response = self.app.list_jobs()

            self.assertFalse(
                response.is_error,
                f"Failed to list jobs after new submission: {response.message}"
            )

            self.assertEqual(
                len(response.jobs),
                1,
                f"Expected 1 job after reset and resubmission, found {len(response.jobs)}."
            )

            print("Successfully submitted a new job after reset.")

        finally:
            # 7. Leave the system clean.
            self.app.reset_system()


if __name__ == "__main__":
    unittest.main()