import json
from pathlib import Path
import subprocess
import tempfile


from playground.api.ports.executor.executor import Executor
from playground.api.globals.globals import (
    FRONTEND_CONTAINER_NAME,
)
from playground.api.ports.executor.executor import ExecutorResponse

class DockerExecutor(Executor):

    def is_running(self) -> bool:
        try:
            result = subprocess.run(
                ["docker", "inspect", "-f", "{{.State.Running}}", FRONTEND_CONTAINER_NAME],
                capture_output=True,
                text=True,
                check=True,
            )

            return result.stdout.strip() == "true"

        except subprocess.CalledProcessError:
            return False

    def execute(self, command: str) -> ExecutorResponse:
        print(f"Executing command in Docker container: {command}")
        result = subprocess.run(
            [
                "docker",
                "exec",
                "-w",
                "/app",
                FRONTEND_CONTAINER_NAME,
                *command,
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        print(f"Command result: {result}.")
        
        return ExecutorResponse(
            is_success=result.returncode == 0,
            return_code=result.returncode,
            stdout=result.stdout,
            stderr=result.stderr,
        )

    def add_workload(self, workload_name: str, job_spec: dict, code: str) -> bool:
        workload_directory = f"/app/workloads/{workload_name}"

        try:
            app_spec = job_spec.get("app")

            original_code_path = (
                app_spec.get("codePath")
                if isinstance(app_spec, dict)
                else None
            )

            # Use a fallback filename for staging when codePath is missing.
            # Do not add a fake codePath to the manifest.
            code_filename = (
                Path(original_code_path).name
                if isinstance(original_code_path, str) and original_code_path
                else "workload.py"
            )

            code_path = f"{workload_directory}/{code_filename}"

            # Copy the manifest without modifying the original.
            manifest = job_spec.copy()

            # Rewrite codePath only if it originally existed.
            if isinstance(app_spec, dict) and "codePath" in app_spec:
                manifest["app"] = app_spec.copy()
                manifest["app"]["codePath"] = code_path

            with tempfile.TemporaryDirectory() as temp_directory:
                temp_path = Path(temp_directory)

                manifest_path = temp_path / "job.json"
                code_file_path = temp_path / code_filename

                manifest_path.write_text(
                    json.dumps(manifest, indent=4),
                    encoding="utf-8",
                )

                code_file_path.write_text(
                    code,
                    encoding="utf-8",
                )

                # Create the workload directory inside the frontend container.
                subprocess.run(
                    [
                        "docker",
                        "exec",
                        FRONTEND_CONTAINER_NAME,
                        "mkdir",
                        "-p",
                        workload_directory,
                    ],
                    check=True,
                    capture_output=True,
                    text=True,
                )

                # Copy the manifest into the container.
                subprocess.run(
                    [
                        "docker",
                        "cp",
                        str(manifest_path),
                        f"{FRONTEND_CONTAINER_NAME}:{workload_directory}/job.json",
                    ],
                    check=True,
                    capture_output=True,
                    text=True,
                )

                # Copy the source code into the container.
                subprocess.run(
                    [
                        "docker",
                        "cp",
                        str(code_file_path),
                        f"{FRONTEND_CONTAINER_NAME}:{code_path}",
                    ],
                    check=True,
                    capture_output=True,
                    text=True,
                )

            return True

        except (subprocess.CalledProcessError, OSError, KeyError, TypeError, ValueError) as error:
            print(f"Failed to add workload '{workload_name}': {error}")
            return False
    
    def stop_container(self, container_name: str) -> bool:
        result = subprocess.run(
            ["docker", "stop", container_name],
            capture_output=True,
            text=True,
            check=False,
        )

        return result.returncode == 0


    def start_container(self, container_name: str) -> bool:
        result = subprocess.run(
            ["docker", "start", container_name],
            capture_output=True,
            text=True,
            check=False,
        )

        return result.returncode == 0
    
    def count_stored_code_files(self, container_name: str) -> int:
        result = subprocess.run(
            [
                "docker",
                "exec",
                container_name,
                "sh",
                "-c",
                "find ./code_storage -type f 2>/dev/null | wc -l",
            ],
            capture_output=True,
            text=True,
            check=True,
        )

        return int(result.stdout.strip())
    
    def is_container_running(self, container_name: str) -> bool:
        try:
            result = subprocess.run(
                [
                    "docker",
                    "inspect",
                    "-f",
                    "{{.State.Running}}",
                    container_name,
                ],
                capture_output=True,
                text=True,
                check=True,
            )

            return result.stdout.strip() == "true"

        except subprocess.CalledProcessError:
            return False
        
    def reset_system(self) -> bool:
        try:
            print("========== RESETTING GT-CLOUD ==========")

            # Stop all services and remove containers.
            subprocess.run(
                ["docker", "compose", "down"],
                check=True,
                capture_output=True,
                text=True,
            )

            # Remove persistent Control Plane code storage.
            subprocess.run(
                [
                    "docker",
                    "volume",
                    "rm",
                    "gt-cloud_control-plane-code",
                ],
                check=False,
                capture_output=True,
                text=True,
            )

            # Rebuild images and start all services.
            subprocess.run(
                ["docker", "compose", "up", "--build", "-d"],
                check=True,
                capture_output=True,
                text=True,
            )

            print("GT-Cloud reset completed successfully.")
            return True

        except subprocess.CalledProcessError as error:
            print(f"GT-Cloud reset failed: {error}")
            print(f"STDOUT: {error.stdout}")
            print(f"STDERR: {error.stderr}")
            return False