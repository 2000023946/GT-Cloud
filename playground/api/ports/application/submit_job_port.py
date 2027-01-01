from abc import ABC, abstractmethod

from playground.api.application.submit_job.submit_job_request import SubmitJobRequest
from playground.api.application.submit_job.submit_job_response import SubmitJobResponse

class SubmitJobPort(ABC):
    @abstractmethod
    def submit_job(self, command: SubmitJobRequest) -> SubmitJobResponse:
        pass