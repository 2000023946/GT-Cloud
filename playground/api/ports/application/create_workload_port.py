from abc import ABC, abstractmethod

class CreateWorkloadPort(ABC):
    @abstractmethod
    def create_workload(self, workload_name: str, job_spec: dict, code: str) -> bool:
        pass