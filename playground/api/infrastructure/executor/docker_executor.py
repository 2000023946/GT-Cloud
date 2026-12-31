import subprocess

from click import command

from playground.api.ports.executor.executor import Executor
from playground.api.globals.globals import (
    FRONTEND_CONTAINER_NAME,
    CONTROL_PLANE_CONTAINER_NAME,
    DATA_PLANE_CONTAINER_NAME,
)


class DockerExecutor(Executor):

    def is_running(self) -> bool:
        containers = [
            FRONTEND_CONTAINER_NAME,
            CONTROL_PLANE_CONTAINER_NAME,
            DATA_PLANE_CONTAINER_NAME,
        ]

        try:
            for container in containers:
                result = subprocess.run(
                    ["docker", "inspect", "-f", "{{.State.Running}}", container],
                    capture_output=True,
                    text=True,
                    check=True,
                )

                if result.stdout.strip() != "true":
                    return False

            return True

        except subprocess.CalledProcessError:
            return False

    def execute(self, command: str) -> str:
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
        if result.returncode != 0:
            raise RuntimeError(result.stderr.strip())

        return result.stdout