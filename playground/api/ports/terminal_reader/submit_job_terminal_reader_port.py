from abc import ABC, abstractmethod

from playground.api.application.submit_job.submit_job_response import SubmitJobResponse

class SubmitJobTerminalReaderPort(ABC):
    @abstractmethod
    def read(self, result: str) -> SubmitJobResponse:
        pass