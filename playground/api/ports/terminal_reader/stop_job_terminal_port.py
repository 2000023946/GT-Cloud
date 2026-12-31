from abc import ABC, abstractmethod

from playground.api.application.stop.stop_job_response import StopJobResponse


class StopJobTerminalReaderPort(ABC):

    @abstractmethod
    def read(self, result: str) -> StopJobResponse:
        pass