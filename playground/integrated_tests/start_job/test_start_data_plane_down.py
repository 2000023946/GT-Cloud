import time
import unittest

from playground.api.app.app import App


class TestStartJobDataPlaneDown(unittest.TestCase):

    def setUp(self):
        self.app = App()

    def wait_for_data_plane(self, timeout_seconds=300):
        start_time = time.time()
        container_name = self.app.get_data_plane_container_name()

        while time.time() - start_time < timeout_seconds:
            if self.app.is_container_running(container_name):
                return True

            time.sleep(2)

        return False

    def test_start_job_when_data_plane_is_down(self):
        control_plane = self.app.get_control_plane_container_name()
        data_plane = self.app.get_data_plane_container_name()

        workload_name = "data_plane_down_test"

        job_spec = {
            "id": "data-plane-down",
            "app": {
                "id": "data-plane-down",
                "codePath": "hello.py",
                "command": "python3 hello.py",
            },
            "resources": {
                "cpu": 1,
                "memory": 128,
            },
        }

        workload_created = self.app.create_workload(
            workload_name,
            job_spec,
            "print('hello')\n",
        )

        self.assertTrue(workload_created, "Failed to create workload.")

        try:
            # Stop Data Plane.
            stopped = self.app.stop_container(data_plane)
            self.assertTrue(stopped, "Failed to stop Data Plane.")

            self.assertFalse(
                self.app.is_container_running(data_plane),
                "Expected Data Plane to be stopped."
            )

            # Submit job while Data Plane is unavailable.
            response = self.app.submit_job(
                f"/app/workloads/{workload_name}/job.json"
            )


            self.assertTrue(response.is_error)
            self.assertEqual(response.status_code, 500)
            self.assertEqual(response.error_type, "DATA_PLANE_FAILED")

            # Verify rollback left no stored code files.
            stored_after = self.app.count_stored_code_files(control_plane)

            self.assertEqual(
                stored_after,
                0,
                "Failed submission left orphaned code in storage."
            )

        finally:
            # Always restart Data Plane.
            started = self.app.start_container(data_plane)
            self.assertTrue(started, "Failed to restart Data Plane.")

            self.assertTrue(
                self.wait_for_data_plane(),
                "Data Plane did not restart successfully."
            )


if __name__ == "__main__":
    unittest.main()