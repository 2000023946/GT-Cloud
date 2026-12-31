from abc import ABC, abstractmethod

class Executor(ABC):
    @abstractmethod
    def is_running(self) -> bool:
        pass

    @abstractmethod
    def execute(self, command: str) -> str:
        pass