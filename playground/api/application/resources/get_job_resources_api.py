from playground.api.application.resources.get_job_resources_request import GetJobResourcesRequest
from playground.api.application.resources.get_job_resources_response import GetJobResourcesResponse
from playground.api.ports.executor.executor import Executor
from playground.api.ports.application.get_job_resources_port import GetJobResourcesPort
from playground.api.ports.terminal_reader.resource_terminal_reader_port import ResourceTerminalReaderPort


class GetJobResourcesApi(GetJobResourcesPort):
    def __init__(
        self, 
        executor: Executor, 
        resources_terminal_reader: ResourceTerminalReaderPort
    ):
        self.executor = executor
        self.resources_terminal_reader = resources_terminal_reader

    def get_job_resources(self, result: GetJobResourcesRequest) -> GetJobResourcesResponse:
        if not self.executor.is_running():
            return GetJobResourcesResponse.executor_not_running()
        
        command = result.generate_command()
        result = self.executor.execute(command)
        response = self.resources_terminal_reader.read(result)
        
        return response