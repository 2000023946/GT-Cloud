from abc import ABC, abstractmethod

from playground.api.application.stop.stop_job_response import StopJobResponse
from playground.api.ports.executor.executor import ExecutorResponse


class StopJobTerminalReaderPort(ABC):

    @abstractmethod
    def read(self, result: ExecutorResponse) -> StopJobResponse:
        pass