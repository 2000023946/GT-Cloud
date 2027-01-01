from abc import ABC, abstractmethod

from playground.api.application.submit_job.submit_job_response import SubmitJobResponse
from playground.api.ports.executor.executor import ExecutorResponse


class SubmitJobTerminalReaderPort(ABC):

    @abstractmethod
    def read(self, result: ExecutorResponse) -> SubmitJobResponse:
        pass