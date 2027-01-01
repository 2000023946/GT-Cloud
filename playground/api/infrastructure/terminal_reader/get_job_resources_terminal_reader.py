from playground.api.application.resources.get_job_resources_response import GetJobResourcesResponse
from playground.api.ports.terminal_reader.resource_terminal_reader_port import ResourceTerminalReaderPort
from playground.api.ports.executor.executor import ExecutorResponse


class GetJobResourcesTerminalReader(ResourceTerminalReaderPort):

    def read(self, result: ExecutorResponse) -> GetJobResourcesResponse:
        output = result.stdout + "\n" + result.stderr

        values = {
            "status_code": 0,
            "is_error": True,
            "message": "",
            "error_type": "",
            "cpu_used": 0.0,
            "memory_used": 0.0,
            "cpu_max": 0.0,
            "memory_max": 0.0,
        }

        if "JOB RESOURCES SUCCESS" in output:
            values["is_error"] = False

        for line in output.splitlines():
            line = line.strip()

            if line.startswith("HTTP Status:"):
                status_code = line.split(":", 1)[1].strip()

                if status_code.isdigit():
                    values["status_code"] = int(status_code)

            elif line.startswith("Error Type:"):
                values["error_type"] = line.split(":", 1)[1].strip()

            elif line.startswith("Message:"):
                values["message"] = line.split(":", 1)[1].strip()

            elif line.startswith("CPU Used:"):
                values["cpu_used"] = float(
                    line.split(":", 1)[1].strip()
                )

            elif line.startswith("Memory Used:"):
                values["memory_used"] = float(
                    line.split(":", 1)[1].strip()
                )

            elif line.startswith("Max CPU:"):
                values["cpu_max"] = float(
                    line.split(":", 1)[1].strip()
                )

            elif line.startswith("Max Memory:"):
                values["memory_max"] = float(
                    line.split(":", 1)[1].strip()
                )

            elif line.startswith("Error:"):
                error = line.split(":", 1)[1].strip()
                values["is_error"] = error.upper() == "YES"

        if "GET JOB RESOURCES FAILED" in output:
            values["is_error"] = True

        return GetJobResourcesResponse(**values)