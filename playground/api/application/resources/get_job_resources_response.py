
from dataclasses import dataclass


@dataclass
class GetJobResourcesResponse:
    status_code: int
    is_error: bool
    message: str
    error_type: str
    cpu_used: float
    memory_used: float
    cpu_max: float
    memory_max: float

    def __str__(self) -> str:
        return (
            f"HTTP Status: {self.status_code}\n"
            f"Error: {self.is_error}\n"
            f"Message: {self.message}\n"
            f"Error Type: {self.error_type}\n"
            f"CPU Used: {self.cpu_used}\n"
            f"Memory Used: {self.memory_used}\n"
            f"CPU Max: {self.cpu_max}\n"
            f"Memory Max: {self.memory_max}"
        )

    @classmethod
    def executor_not_running(cls):
        return cls(
            status_code=503,
            is_error=True,
            message="The executor is not running.",
            error_type="EXECUTOR_NOT_RUNNING",
            cpu_used=0.0,
            memory_used=0.0,
            cpu_max=0.0,
            memory_max=0.0,
        )
