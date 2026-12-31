from abc import ABC, abstractmethod

from playground.api.application.list_job.list_job_response import ListJobsResponse

class ListJobTerminalReaderPort(ABC):
    @abstractmethod
    def read(self, result: str) -> ListJobsResponse:
        pass