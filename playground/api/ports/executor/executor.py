from abc import ABC, abstractmethod
from dataclasses import dataclass

@dataclass
class ExecutorResponse:
    is_success: bool
    return_code: int
    stdout: str
    stderr: str

class Executor(ABC):
    @abstractmethod
    def is_running(self) -> bool:
        pass

    @abstractmethod
    def execute(self, command: str) -> ExecutorResponse:
        pass
    
    @abstractmethod
    def add_workload(self, workload_name: str, job_spec: dict, code: str) -> bool:
        pass
    
    @abstractmethod
    def stop_container(self, container_name: str) -> bool:
        pass
    @abstractmethod
    def start_container(self, container_name: str) -> bool:
        pass
    
    @abstractmethod
    def count_stored_code_files(self) -> int:
        pass
    
    @abstractmethod
    def is_container_running(self, container_name: str) -> bool:
        pass
    
    @abstractmethod
    def reset_system(self) -> bool:
        pass