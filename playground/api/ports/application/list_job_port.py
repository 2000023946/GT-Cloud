from abc import ABC, abstractmethod
from dataclasses import dataclass

from playground.api.application.list_job.list_job_request import ListJobPortRequest
from playground.api.application.list_job.list_job_response import ListJobsResponse
    
class ListJobPort(ABC):
    @abstractmethod
    def list_job(self, request: ListJobPortRequest) -> ListJobsResponse:
        pass