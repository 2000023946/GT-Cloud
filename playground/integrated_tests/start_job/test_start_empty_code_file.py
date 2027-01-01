import unittest

from playground.api.app.app import App


class TestEmptyCodeFile(unittest.TestCase):

    def setUp(self):
        self.app = App()

    def test_submit_empty_code_file(self):

        workload_name = "empty_code_file"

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
            "",
        )

        self.assertTrue(
            workload_created,
            "Failed to create empty-code workload.",
        )

        workload_path = f"/app/workloads/{workload_name}/job.json"

        response = self.app.submit_job(workload_path)

        self.assertTrue(
            response.is_error,
            "Expected submission of an empty code file to fail.",
        )

        self.assertEqual(
            response.status_code,
            400,
            "Expected HTTP 400 for an empty code file.",
        )

        self.assertIn(
            "Code File cannot be empty",
            response.message,
        )


if __name__ == "__main__":
    unittest.main()