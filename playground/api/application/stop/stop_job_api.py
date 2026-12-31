
from playground.api.application.stop.stop_job_request import StopJobRequest
from playground.api.application.stop.stop_job_response import StopJobResponse
from playground.api.ports.executor.executor import Executor
from playground.api.ports.terminal_reader.resource_terminal_reader_port import ResourceTerminalReaderPort
from playground.api.ports.application.stop_job_port import StopJobPort


class StopJobApi(StopJobPort):
    def __init__(
            self, 
            executor: Executor, 
            resources_terminal_reader: ResourceTerminalReaderPort
        ):
            self.executor = executor
            self.resources_terminal_reader = resources_terminal_reader

    def stop_job(self, request: StopJobRequest) -> StopJobResponse:
        if not self.executor.is_running():
            return self.resources_terminal_reader.executor_not_running()
        
        command = request.generate_command()
        result = self.executor.execute(command)
        response = self.resources_terminal_reader.read(result)
        
        return response