
from dataclasses import dataclass


@dataclass
class GetJobLogsResponse:
    status_code: int
    is_error: bool
    message: str
    error_type: str
    stdout: str
    stderr: str

    def __str__(self) -> str:
        return (
            f"HTTP Status: {self.status_code}\n"
            f"Error: {self.is_error}\n"
            f"Message: {self.message}\n"
            f"Error Type: {self.error_type}\n"
            f"Stdout:\n{self.stdout}\n"
            f"Stderr:\n{self.stderr}"
        )

    @classmethod
    def executor_not_running(cls):
        return cls(
            status_code=503,
            is_error=True,
            message="The executor is not running.",
            error_type="EXECUTOR_NOT_RUNNING",
            stdout="",
            stderr="",
        )
