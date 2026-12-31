from abc import ABC, abstractmethod

class ApiRequestPort(ABC):

    @abstractmethod
    def generate_command(self) -> list[str]:
        pass