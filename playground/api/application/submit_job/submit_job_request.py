from dataclasses import dataclass
from pathlib import Path

from playground.api.ports.application.api_request_port import ApiRequestPort


@dataclass
class SubmitJobRequest(ApiRequestPort):
    job_file: Path

    def generate_command(self) -> list[str]:
        return ["npm", "start", "--", "submit", str(self.job_file)]