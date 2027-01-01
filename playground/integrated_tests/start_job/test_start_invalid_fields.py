import unittest

from playground.api.app.app import App


class TestInvalidJobFields(unittest.TestCase):

    def setUp(self):
        self.app = App()

    def test_invalid_job_fields(self):
        cases = [
            ("empty name", {"id": ""}, {}, "Name cannot be empty"),
            ("empty command", {"command": ""}, {}, "Start Command cannot be empty"),
            ("zero cpu", {}, {"cpu": 0}, "CPU count must be greater than 0"),
            ("cpu above maximum", {}, {"cpu": 99}, "CPU count exceeds maximum allowed CPU"),
            ("negative memory", {}, {"memory": -1}, "Memory usage must be greater than 0"),
            ("memory above maximum", {}, {"memory": 999999}, "Memory usage exceeds maximum allowed memory"),
            ("non-integer cpu", {}, {"cpu": "two"}, "cpu_resource must be an integer"),
            ("non-integer memory", {}, {"memory": "lots"}, "memory_resource must be an integer"),
        ]


        for index, (name, app_overrides, resource_overrides, expected_message) in enumerate(cases):
            with self.subTest(case=name):

                app_spec = {
                    "id": "invalid-fields",
                    "command": "python3 hello.py",
                    "codePath": "hello.py",
                }

                app_spec.update(app_overrides)

                resources = {
                    "cpu": 1,
                    "memory": 128,
                }

                resources.update(resource_overrides)

                job_spec = {
                    "id": "invalid-fields",
                    "app": app_spec,
                    "resources": resources,
                }


                workload_name = f"invalid_fields_{index}"

                workload_created = self.app.create_workload(
                    workload_name,
                    job_spec,
                    "print('hello')\n",
                )

                self.assertTrue(
                    workload_created,
                    f"Failed to create workload for: {name}",
                )

                workload_path = f"/app/workloads/{workload_name}/job.json"

                response = self.app.submit_job(workload_path)


                self.assertTrue(
                    response.is_error,
                    f"Expected submission to fail for: {name}",
                )

                self.assertEqual(
                    response.status_code,
                    400,
                    f"Expected HTTP 400 for {name}, received "
                    f"{response.status_code}. Message: {response.message}",
                )

                self.assertIn(
                    expected_message,
                    response.message,
                    f"Expected validation message for {name}.",
                )



if __name__ == "__main__":
    unittest.main()