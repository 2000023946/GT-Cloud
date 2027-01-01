from playground.api.application.list_job.list_job_request import ListJobPortRequest
from playground.api.ports.executor.executor import Executor
from playground.api.ports.application.list_job_port import ListJobPort
from playground.api.ports.terminal_reader.logs_terminal_reader_port import LogsTerminalReaderPort
from playground.api.application.list_job.list_job_response import ListJobsResponse


class ListJobApi(ListJobPort):
    def __init__(
        self, 
        executor: Executor, 
        terminal_reader: LogsTerminalReaderPort
    ):
        self.executor = executor
        self.terminal_reader = terminal_reader

    def list_job(self, request: ListJobPortRequest) -> ListJobsResponse:
        if not self.executor.is_running():
            return ListJobsResponse.executor_not_running()

        command = request.generate_command()
        result = self.executor.execute(command)
        return self.terminal_reader.read(result)