

from playground.api.application.stop.stop_job_response import StopJobResponse
from playground.api.ports.terminal_reader.stop_job_terminal_port import StopJobTerminalReaderPort


class StopJobTerminalReader(StopJobTerminalReaderPort):

    def read(self, result: str) -> StopJobResponse:
        values = {
            "status_code": 0,
            "is_success": False,
            "is_error": True,
            "message": "",
            "error_type": "",
        }

        if "STOP JOB SUCCESS" in result:
            values["is_success"] = True
            values["is_error"] = False

        for line in result.splitlines():
            line = line.strip()

            if line.startswith("HTTP Status:"):
                status_code = line.split(":", 1)[1].strip()

                if status_code.isdigit():
                    values["status_code"] = int(status_code)

            elif line.startswith("Status:"):
                status = line.split(":", 1)[1].strip()

                if status == "STOPPED":
                    values["is_success"] = True
                    values["is_error"] = False
                elif status == "FAILED":
                    values["is_success"] = False
                    values["is_error"] = True

            elif line.startswith("Error:"):
                error = line.split(":", 1)[1].strip()
                values["is_error"] = error.upper() == "YES"
                values["is_success"] = not values["is_error"]

            elif line.startswith("Message:"):
                values["message"] = line.split(":", 1)[1].strip()

            elif line.startswith("Error Type:"):
                values["error_type"] = line.split(":", 1)[1].strip()

        return StopJobResponse(**values)