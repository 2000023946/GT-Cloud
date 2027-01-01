from abc import ABC, abstractmethod

class ResetSystemPort(ABC):
    @abstractmethod
    def reset_system(self) -> bool:
        pass