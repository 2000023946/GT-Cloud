from playground.api.application.logs.get_job_logs_request import GetJobLogsRequest
from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.ports.executor.executor import Executor
from playground.api.ports.application.job_logs_port import JobLogsPort
from playground.api.ports.terminal_reader.logs_terminal_reader_port import LogsTerminalReaderPort


class GetJobLogsApi(JobLogsPort):
    def __init__(
        self, 
        logs_terminal_reader: LogsTerminalReaderPort, 
        terminal_executor: Executor
    ):
        self.logs_terminal_reader = logs_terminal_reader
        self.terminal_executor = terminal_executor

    def get_logs(self, request: GetJobLogsRequest) -> GetJobLogsResponse:
        if not self.terminal_executor.is_running():
            return GetJobLogsResponse.executor_not_running()
        
        command = request.generate_command()
        result = self.terminal_executor.execute(command)
        # Use the terminal reader to parse the result into a response object
        response = self.logs_terminal_reader.read(result)

        return response
