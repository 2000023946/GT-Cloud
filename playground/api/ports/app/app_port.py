from abc import ABC, abstractmethod

from playground.api.application.list_job.list_job_response import ListJobsResponse
from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.application.resources.get_job_resources_response import GetJobResourcesResponse
from playground.api.application.stop.stop_job_response import StopJobResponse
from playground.api.application.submit_job.submit_job_response import SubmitJobResponse

class AppPort(ABC):

    @abstractmethod
    def submit_job(self, job_file: str) -> SubmitJobResponse:
        pass
    
    @abstractmethod
    def stop_job(self, job_id: str) -> StopJobResponse:
        pass
    
    @abstractmethod
    def list_jobs(self) -> ListJobsResponse:
        pass
    
    @abstractmethod
    def get_job_logs(self, job_id: str) -> GetJobLogsResponse:
        pass
    
    @abstractmethod
    def get_job_resources(self, job_id: str) -> GetJobResourcesResponse:
        pass
    
    @abstractmethod
    def create_workload(self, workload_name: str, job_spec: dict, code: str) -> bool:
        pass
    
    @abstractmethod
    def stop_container(self, container_name: str) -> bool:
        pass
    
    @abstractmethod
    def start_container(self, container_name: str) -> bool:
        pass
    
    @abstractmethod
    def get_control_plane_container_name(self) -> str:
        pass
    
    @abstractmethod
    def get_data_plane_container_name(self) -> str:
        pass
    
    @abstractmethod
    def count_stored_code_files(self, container_name: str) -> int:
        pass
    
    @abstractmethod
    def is_container_running(self, container_name: str) -> bool:
        pass
    
    @abstractmethod
    def reset_system(self) -> bool:
        pass