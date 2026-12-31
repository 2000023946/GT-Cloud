from abc import ABC, abstractmethod

from playground.api.application.logs.get_job_logs_request import GetJobLogsRequest

class LogsTerminalReaderPort(ABC):
    @abstractmethod
    def read(self, result: str) -> GetJobLogsRequest:
        pass