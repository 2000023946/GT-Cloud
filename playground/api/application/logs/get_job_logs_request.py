from dataclasses import dataclass

from playground.api.ports.application.api_request_port import ApiRequestPort


@dataclass
class GetJobLogsRequest(ApiRequestPort):
    job_id: str

    def generate_command(self) -> list[str]:
        return ["npm", "start", "--", "logs", self.job_id]