from dataclasses import dataclass

from playground.api.ports.application.api_request_port import ApiRequestPort


@dataclass
class StopJobRequest(ApiRequestPort):
    job_id: str

    def generate_command(self) -> list[str]:
        return ["npm", "start", "--", "stop", self.job_id]