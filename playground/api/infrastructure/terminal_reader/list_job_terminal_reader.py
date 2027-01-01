from playground.api.application.list_job.list_job_response import ListJobsResponse
from playground.api.ports.terminal_reader.list_job_terminal_reader_port import ListJobTerminalReaderPort
from playground.api.ports.executor.executor import ExecutorResponse


class ListJobsTerminalReader(ListJobTerminalReaderPort):

    def read(self, result: ExecutorResponse) -> ListJobsResponse:
        output = result.stdout + "\n" + result.stderr

        values = {
            "status_code": 0,
            "jobs": [],
            "is_error": False,
            "message": "",
            "error_type": "",
        }

        if "LIST JOBS FAILED" in output:
            values["is_error"] = True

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

        if values["is_error"]:
            return ListJobsResponse(**values)

        for line in output.splitlines():
            if "│" not in line:
                continue

            columns = [column.strip() for column in line.split("│")]

            if len(columns) > 2 and columns[1].isdigit():
                job_id = columns[2].strip("'\"")

                if job_id:
                    values["jobs"].append(job_id)

        return ListJobsResponse(**values)