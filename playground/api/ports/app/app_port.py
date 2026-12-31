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