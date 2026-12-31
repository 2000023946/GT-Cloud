

from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.ports.terminal_reader.logs_terminal_reader_port import LogsTerminalReaderPort


class GetJobLogsTerminalReader(LogsTerminalReaderPort):

    def read(self, result: str) -> GetJobLogsResponse:
        values = {
            "status_code": 200,
            "is_error": False,
            "message": "",
            "error_type": "",
            "stdout": "",
            "stderr": "",
        }

        lines = result.splitlines()

        if "GET JOB LOGS FAILED" in result:
            values["is_error"] = True

        for line in lines:
            line = line.strip()

            if line.startswith("HTTP Status:"):
                values["status_code"] = int(
                    line.split(":", 1)[1].strip()
                )

            elif line.startswith("Error Type:"):
                values["error_type"] = line.split(":", 1)[1].strip()

            elif line.startswith("Message:"):
                values["message"] = line.split(":", 1)[1].strip()

        if values["is_error"]:
            return GetJobLogsResponse(**values)

        collecting_stdout = False
        collecting_stderr = False

        stdout_lines = []
        stderr_lines = []

        for line in lines:
            stripped = line.strip()

            if stripped == "---------- STDOUT ----------":
                collecting_stdout = True
                collecting_stderr = False
                continue

            if stripped == "---------- STDERR ----------":
                collecting_stdout = False
                collecting_stderr = True
                continue

            if stripped.startswith("=========="):
                collecting_stdout = False
                collecting_stderr = False
                continue

            if collecting_stdout:
                stdout_lines.append(line)

            elif collecting_stderr:
                stderr_lines.append(line)

        values["stdout"] = "\n".join(stdout_lines).strip()
        values["stderr"] = "\n".join(stderr_lines).strip()

        return GetJobLogsResponse(**values)