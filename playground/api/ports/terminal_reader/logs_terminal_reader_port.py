from abc import ABC, abstractmethod

from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.ports.executor.executor import ExecutorResponse

class LogsTerminalReaderPort(ABC):

    @abstractmethod
    def read(self, result: ExecutorResponse) -> GetJobLogsResponse:
        pass