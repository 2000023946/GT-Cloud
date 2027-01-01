from abc import ABC, abstractmethod

from playground.api.application.resources.get_job_resources_response import GetJobResourcesResponse
from playground.api.ports.executor.executor import ExecutorResponse


class ResourceTerminalReaderPort(ABC):

    @abstractmethod
    def read(self, result: ExecutorResponse) -> GetJobResourcesResponse:
        pass