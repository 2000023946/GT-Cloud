
import unittest

from playground.api.app.app import App


class TestGetLogsNonexistentJob(unittest.TestCase):

    def setUp(self):
        self.app = App()


        self.assertTrue(
            self.app.reset_system(),
            "Failed to reset GT-Cloud.",
        )


    def test_get_logs_nonexistent_job(self):

        nonexistent_job_id = "nonexistent-job-id-12345"

        response = self.app.get_job_logs(nonexistent_job_id)


        self.assertTrue(
            response.is_error,
            "Expected an error when retrieving logs for a nonexistent job."
        )

        self.assertEqual(
            response.status_code,
            404,
            f"Expected HTTP 404, received {response.status_code}."
        )

        self.assertEqual(
            response.error_type,
            "JOB_NOT_FOUND",
            f"Expected JOB_NOT_FOUND, received {response.error_type}."
        )



if __name__ == "__main__":
    unittest.main()