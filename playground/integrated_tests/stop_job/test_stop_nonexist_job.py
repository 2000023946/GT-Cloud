import unittest

from playground.api.app.app import App


class TestStopNonexistentJob(unittest.TestCase):

    def setUp(self):
        self.app = App()
        self.assertTrue(
            self.app.reset_system(),
            "Failed to reset GT-Cloud."
        )

    def test_stop_nonexistent_job(self):
        nonexistent_job_id = "nonexistent-job-id-12345"

        response = self.app.stop_job(nonexistent_job_id)


        self.assertTrue(
            response.is_error,
            "Expected an error when stopping a nonexistent job."
        )

        self.assertFalse(
            response.is_success,
            "Stopping a nonexistent job should not succeed."
        )

        self.assertEqual(
            response.status_code,
            404,
            f"Expected HTTP 404, received HTTP {response.status_code}. "
            f"Message: {response.message}"
        )


if __name__ == "__main__":
    unittest.main()