from abc import ABC, abstractmethod

from playground.api.application.resources.get_job_resources_request import GetJobResourcesRequest
from playground.api.application.resources.get_job_resources_response import GetJobResourcesResponse

class GetJobResourcesPort(ABC):
    @abstractmethod
    def get_job_resources(self, request: GetJobResourcesRequest) -> GetJobResourcesResponse:
        pass