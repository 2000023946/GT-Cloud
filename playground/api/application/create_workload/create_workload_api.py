from playground.api.ports.application.create_workload_port import CreateWorkloadPort
from playground.api.ports.executor.executor import Executor


class CreateWorkloadApi(CreateWorkloadPort):
    def __init__(self, executor: Executor):
        self.executor = executor

    def create_workload(self, workload_name: str, job_spec: dict, code: str) -> bool:
        return self.executor.add_workload(workload_name, job_spec, code)