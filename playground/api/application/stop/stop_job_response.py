
from dataclasses import dataclass


@dataclass
class StopJobResponse:
    status_code: int
    is_success: bool
    is_error: bool
    message: str
    error_type: str

    def __str__(self) -> str:
        return (
            f"HTTP Status: {self.status_code}\n"
            f"Success: {self.is_success}\n"
            f"Error: {self.is_error}\n"
            f"Message: {self.message}\n"
            f"Error Type: {self.error_type}"
        )

    @classmethod
    def executor_not_running(cls):
        return cls(
            status_code=503,
            is_success=False,
            is_error=True,
            message="The executor is not running.",
            error_type="EXECUTOR_NOT_RUNNING",
        )
