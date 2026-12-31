from playground.api.application.list_job.list_job_response import ListJobsResponse
from playground.api.application.logs.get_job_logs_request import GetJobLogsRequest
from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.application.logs.get_job_logs_response import GetJobLogsResponse
from playground.api.application.resources.get_job_resources_request import GetJobResourcesRequest
from playground.api.application.resources.get_job_resources_response import GetJobResourcesResponse
from playground.api.application.stop.stop_job_response import StopJobResponse
from playground.api.application.submit_job.submit_job_api import SubmitJobApi
from playground.api.application.submit_job.submit_job_response import SubmitJobResponse
from playground.api.bootstrap.bootstrap import Bootstrap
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