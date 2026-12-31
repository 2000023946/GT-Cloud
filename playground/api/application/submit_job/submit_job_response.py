
from dataclasses import dataclass


@dataclass
class SubmitJobResponse:
    status_code: int
    status: str
    message: str
    is_error: bool
    error_type: str

    def __str__(self) -> str:
        return (
            f"HTTP Status: {self.status_code}\n"
            f"Status: {self.status}\n"
            f"Message: {self.message}\n"
            f"Error: {self.is_error}\n"
            f"Error Type: {self.error_type}"
        )

    @classmethod
    def executor_not_running(cls):
        return cls(
            status_code=503,
            status="FAILED",
            message="The executor is not running.",
            is_error=True,
            error_type="EXECUTOR_NOT_RUNNING",
        )
