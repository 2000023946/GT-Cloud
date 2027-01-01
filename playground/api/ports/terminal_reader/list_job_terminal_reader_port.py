from abc import ABC, abstractmethod

from playground.api.application.list_job.list_job_response import ListJobsResponse
from playground.api.ports.executor.executor import ExecutorResponse


class ListJobTerminalReaderPort(ABC):

    @abstractmethod
    def read(self, result: ExecutorResponse) -> ListJobsResponse:
        pass