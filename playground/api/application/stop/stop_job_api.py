
from playground.api.application.stop.stop_job_request import StopJobRequest
from playground.api.application.stop.stop_job_response import StopJobResponse
from playground.api.ports.executor.executor import Executor
from playground.api.ports.terminal_reader.resource_terminal_reader_port import ResourceTerminalReaderPort
from playground.api.ports.application.stop_job_port import StopJobPort
from playground.api.ports.terminal_reader.stop_job_terminal_port import StopJobTerminalReaderPort


class StopJobApi(StopJobPort):
    def __init__(
            self, 
            executor: Executor, 
            stop_terminal_reader: StopJobTerminalReaderPort
        ):
            self.executor = executor
            self.stop_terminal_reader = stop_terminal_reader

    def stop_job(self, request: StopJobRequest) -> StopJobResponse:
        if not self.executor.is_running():
            return StopJobResponse.executor_not_running()
        
        command = request.generate_command()
        result = self.executor.execute(command)
        response = self.stop_terminal_reader.read(result)
        
        return response