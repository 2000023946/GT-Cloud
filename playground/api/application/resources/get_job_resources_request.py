from dataclasses import dataclass

from playground.api.ports.application.api_request_port import ApiRequestPort


@dataclass
class GetJobResourcesRequest(ApiRequestPort):
    job_id: str

    def generate_command(self) -> list[str]:
        return ["npm", "start", "--", "resources", self.job_id]