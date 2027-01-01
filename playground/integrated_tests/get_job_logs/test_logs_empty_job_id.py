import unittest

from playground.api.app.app import App


class TestGetLogsEmptyJobId(unittest.TestCase):

    def setUp(self):
        self.app = App()

    def test_get_logs_empty_job_id(self):
        response = self.app.get_job_logs("")

        self.assertTrue(
            response.is_error,
            "Expected a client-side error when retrieving logs with an empty job ID.",
        )

        self.assertEqual(
            response.status_code,
            0,
            "Expected status 0 because no HTTP request should be sent.",
        )


if __name__ == "__main__":
    unittest.main()