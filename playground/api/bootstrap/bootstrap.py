from playground.api.application.create_workload.create_workload_api import CreateWorkloadApi
from playground.api.application.list_job.list_job_api import ListJobApi
from playground.api.application.logs.get_job_logs_api import GetJobLogsApi
from playground.api.application.reset_system.reset_system_api import ResetSystemApi
from playground.api.application.resources.get_job_resources_api import GetJobResourcesApi
from playground.api.application.stop.stop_job_api import StopJobApi
from playground.api.application.submit_job.submit_job_api import SubmitJobApi
from playground.api.infrastructure.executor.docker_executor import DockerExecutor
from playground.api.infrastructure.terminal_reader.get_job_logs_terminal_reader import GetJobLogsTerminalReader
from playground.api.infrastructure.terminal_reader.get_job_resources_terminal_reader import GetJobResourcesTerminalReader
from playground.api.infrastructure.terminal_reader.list_job_terminal_reader import ListJobsTerminalReader
from playground.api.infrastructure.terminal_reader.stop_job_terminal_reader import StopJobTerminalReader
from playground.api.infrastructure.terminal_reader.submit_job_terminal_reader import SubmitJobTerminalReader


class Bootstrap:
    def __init__(self):
        self.docker_executor = DockerExecutor()
        
        self.submit_job_terminal_reader = SubmitJobTerminalReader()
        self.stop_job_terminal_reader = StopJobTerminalReader()
        self.list_jobs_terminal_reader = ListJobsTerminalReader()
        self.resource_terminal_reader = GetJobResourcesTerminalReader()
        self.logs_terminal_reader = GetJobLogsTerminalReader()
        
        self.submit_job_api = SubmitJobApi(self.docker_executor, self.submit_job_terminal_reader)
        self.stop_job_api = StopJobApi(self.docker_executor, self.stop_job_terminal_reader)
        self.list_jobs_api = ListJobApi(self.docker_executor, self.list_jobs_terminal_reader)
        self.get_job_resources_api = GetJobResourcesApi(self.docker_executor, self.resource_terminal_reader)
        self.get_job_logs_api = GetJobLogsApi(self.logs_terminal_reader, self.docker_executor)
        self.create_workload_api = CreateWorkloadApi(self.docker_executor)
        self.reset_system_api = ResetSystemApi(self.docker_executor)
