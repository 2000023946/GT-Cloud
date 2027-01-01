from abc import ABC, abstractmethod

from playground.api.application.stop.stop_job_request import StopJobRequest
from playground.api.application.stop.stop_job_response import StopJobResponse

class StopJobPort(ABC):
    @abstractmethod
    def stop_job(self, command: StopJobRequest) -> StopJobResponse:
        pass