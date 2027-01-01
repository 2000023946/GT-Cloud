from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.ports.terminal_reader.logs_terminal_reader_port import LogsTerminalReaderPort
from playground.api.ports.executor.executor import ExecutorResponse


class GetJobLogsTerminalReader(LogsTerminalReaderPort):

    def read(self, result: ExecutorResponse) -> GetJobLogsResponse:
        output = result.stdout + "\n" + result.stderr
        lines = output.splitlines()

        print(f"Reading job logs from terminal output: {output}")
        print(f"Executor success: {result.is_success}")
        print(f"Executor return code: {result.return_code}")

        values = {
            "status_code": 0,
            "is_error": not result.is_success,
            "message": "",
            "error_type": "",
            "stdout": "",
            "stderr": "",
        }

        for line in lines:
            line = line.strip()

            if line.startswith("HTTP Status:"):
                try:
                    values["status_code"] = int(
                        line.split(":", 1)[1].strip()
                    )
                except ValueError:
                    values["status_code"] = 0

            elif line.startswith("Error Type:"):
                values["error_type"] = line.split(":", 1)[1].strip()

            elif line.startswith("Message:"):
                values["message"] = line.split(":", 1)[1].strip()

            elif line == "Error: YES":
                values["is_error"] = True

            elif line == "Status: FAILED":
                values["is_error"] = True

        # An HTTP error is still a received HTTP response.
        if values["status_code"] >= 400:
            values["is_error"] = True

        if "GET JOB LOGS FAILED" in output:
            values["is_error"] = True

        # A nonzero CLI exit code must never be interpreted as success.
        if not result.is_success:
            values["is_error"] = True

        if values["is_error"]:
            if not values["message"]:
                values["message"] = (
                    result.stderr.strip()
                    or "Failed to retrieve job logs."
                )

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