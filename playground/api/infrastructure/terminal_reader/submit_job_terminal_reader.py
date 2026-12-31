from playground.api.application.submit_job.submit_job_response import (
    SubmitJobResponse,
)
from playground.api.ports.terminal_reader.submit_job_terminal_reader_port import (
    SubmitJobTerminalReaderPort,
)


class SubmitJobTerminalReader(SubmitJobTerminalReaderPort):

    def read(self, result: str) -> SubmitJobResponse:
        values = {
            "status_code": 0,
            "status": "FAILED",
            "message": "",
            "is_error": True,
            "error_type": "",
        }

        if "SUBMIT JOB SUCCESS" in result:
            values["status"] = "SUCCESS"
            values["is_error"] = False

        for line in result.splitlines():
            line = line.strip()

            if line.startswith("HTTP Status:"):
                values["status_code"] = int(
                    line.split(":", 1)[1].strip()
                )

            elif line.startswith("Status:"):
                values["status"] = line.split(":", 1)[1].strip()

            elif line.startswith("Message:"):
                values["message"] = line.split(":", 1)[1].strip()

            elif line.startswith("Error:"):
                error = line.split(":", 1)[1].strip()
                values["is_error"] = error.upper() == "YES"

            elif line.startswith("Error Type:"):
                values["error_type"] = line.split(":", 1)[1].strip()

        if "SUBMIT JOB FAILED" in result:
            values["is_error"] = True
            values["status"] = "FAILED"

        return SubmitJobResponse(**values)