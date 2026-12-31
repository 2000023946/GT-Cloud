
from dataclasses import dataclass


@dataclass
class ListJobsResponse:
    status_code: int
    jobs: list[str]
    is_error: bool
    message: str
    error_type: str

    def __str__(self) -> str:
        jobs_output = (
            "\n".join(
                f"  {index}. {job}"
                for index, job in enumerate(self.jobs, start=1)
            )
            if self.jobs
            else "  No jobs found."
        )

        return (
            "========== LIST JOBS RESPONSE ==========\n\n"
            f"HTTP Status: {self.status_code}\n"
            f"Error: {'YES' if self.is_error else 'NO'}\n"
            f"Message: {self.message}\n"
            f"Error Type: {self.error_type}\n\n"
            f"Jobs ({len(self.jobs)}):\n"
            f"{jobs_output}\n\n"
            "========================================"
        )

    @classmethod
    def executor_not_running(cls):
        return cls(
            status_code=503,
            jobs=[],
            is_error=True,
            message="The executor is not running.",
            error_type="EXECUTOR_NOT_RUNNING",
        )
