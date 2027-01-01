from abc import ABC, abstractmethod

from playground.api.application.logs.get_job_logs_request import GetJobLogsRequest
from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse

class JobLogsPort(ABC):
    @abstractmethod
    def get_logs(self, request: GetJobLogsRequest) -> GetJobLogsResponse:
        pass