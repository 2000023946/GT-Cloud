from playground.api.application.list_job.list_job_response import ListJobsResponse
from playground.api.application.logs.get_job_logs_request import GetJobLogsRequest
from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.application.reset_system.reset_system_request import ResetSystemRequest
from playground.api.application.resources.get_job_resources_request import GetJobResourcesRequest
from playground.api.application.resources.get_job_resources_response import GetJobResourcesResponse
from playground.api.application.stop.stop_job_response import StopJobResponse
from playground.api.application.submit_job.submit_job_api import SubmitJobApi
from playground.api.application.submit_job.submit_job_response import SubmitJobResponse
from playground.api.bootstrap.bootstrap import Bootstrap
from playground.api.globals.globals import CONTROL_PLANE_CONTAINER_NAME, DATA_PLANE_CONTAINER_NAME
from playground.api.ports.app.app_port import AppPort
from playground.api.application.list_job.list_job_request import ListJobPortRequest
from playground.api.application.stop.stop_job_request import StopJobRequest
from playground.api.application.submit_job.submit_job_request import SubmitJobRequest


class App(AppPort):
    def __init__(self):
        bootstrap = Bootstrap()
        self.submit_job_api = bootstrap.submit_job_api
        self.stop_job_api = bootstrap.stop_job_api
        self.list_job_api = bootstrap.list_jobs_api
        self.get_job_resources_api = bootstrap.get_job_resources_api
        self.get_job_logs_api = bootstrap.get_job_logs_api
        self.create_workload_api = bootstrap.create_workload_api
        self.executor_api = bootstrap.docker_executor
        self.reset_system_api = bootstrap.reset_system_api
        
        self.reset_system()

    def submit_job(self, job_file: str) -> SubmitJobResponse:
        return self.submit_job_api.submit_job(SubmitJobRequest(job_file=job_file))

    def stop_job(self, job_id: str) -> StopJobResponse:
        return self.stop_job_api.stop_job(StopJobRequest(job_id=job_id))

    def list_jobs(self) -> ListJobsResponse:
        return self.list_job_api.list_job(ListJobPortRequest())

    def get_job_logs(self, job_id: str) -> GetJobLogsResponse:
        return self.get_job_logs_api.get_logs(GetJobLogsRequest(job_id=job_id))

    def get_job_resources(self, job_id: str) -> GetJobResourcesResponse:
        return self.get_job_resources_api.get_job_resources(GetJobResourcesRequest(job_id=job_id))
    
    def create_workload(self, workload_name: str, job_spec: dict, code: str) -> bool:
        return self.create_workload_api.create_workload(workload_name, job_spec, code)
    
    def stop_container(self, container_name: str) -> bool:
        return self.executor_api.stop_container(container_name)
    
    def start_container(self, container_name: str) -> bool:
        return self.executor_api.start_container(container_name)
    
    def get_control_plane_container_name(self) -> str:
        return CONTROL_PLANE_CONTAINER_NAME
    
    def get_data_plane_container_name(self) -> str:
        return DATA_PLANE_CONTAINER_NAME
    
    def count_stored_code_files(self, container_name: str) -> int:
        return self.executor_api.count_stored_code_files(container_name)
    
    def is_container_running(self, container_name: str) -> bool:
        return self.executor_api.is_container_running(container_name)

    def reset_system(self) -> bool:
        return self.reset_system_api.reset_system(ResetSystemRequest())
