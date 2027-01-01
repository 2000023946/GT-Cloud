from playground.api.application.stop.stop_job_response import StopJobResponse
from playground.api.ports.terminal_reader.stop_job_terminal_port import StopJobTerminalReaderPort
from playground.api.ports.executor.executor import ExecutorResponse


class StopJobTerminalReader(StopJobTerminalReaderPort):

    def read(self, result: ExecutorResponse) -> StopJobResponse:
        output = result.stdout + "\n" + result.stderr

        values = {
            "status_code": 0,
            "is_success": False,
            "is_error": True,
            "message": "",
            "error_type": "",
        }

        if "STOP JOB SUCCESS" in output:
            values["is_success"] = True
            values["is_error"] = False

        for line in output.splitlines():
            line = line.strip()

            if line.startswith("HTTP Status:"):
                status_code = line.split(":", 1)[1].strip()

                if status_code.isdigit():
                    values["status_code"] = int(status_code)

            elif line.startswith("Status:"):
                status = line.split(":", 1)[1].strip().upper()

                if status == "STOPPED":
                    values["is_success"] = True
                    values["is_error"] = False
                elif status == "FAILED":
                    values["is_success"] = False
                    values["is_error"] = True

            elif line.startswith("Error:"):
                error = line.split(":", 1)[1].strip()
                normalized_error = error.upper()

                if normalized_error in ("YES", "TRUE"):
                    values["is_error"] = True
                    values["is_success"] = False

                elif normalized_error in ("NO", "FALSE"):
                    values["is_error"] = False
                    values["is_success"] = True

                elif error:
                    values["message"] = error
                    values["is_error"] = True
                    values["is_success"] = False

            elif line.startswith("Message:"):
                values["message"] = line.split(":", 1)[1].strip()

            elif line.startswith("Error Type:"):
                values["error_type"] = line.split(":", 1)[1].strip()

        return StopJobResponse(**values)