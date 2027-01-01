import unittest

from playground.api.app import app
from playground.api.app.app import App


class TestStopEmptyJobId(unittest.TestCase):

    def setUp(self):
        self.app = App()
        self.assertTrue(
            self.app.reset_system(),
            "Failed to reset GT-Cloud."
        )

    def test_stop_empty_job_id(self):
        response = self.app.stop_job("")


        self.assertFalse(
            response.is_success,
            "Stopping a job with an empty ID should not succeed."
        )

        self.assertTrue(
            response.is_error,
            "Expected an error when stopping a job with an empty ID."
        )



if __name__ == "__main__":
    unittest.main()