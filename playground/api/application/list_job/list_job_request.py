from dataclasses import dataclass

from playground.api.ports.application.api_request_port import ApiRequestPort


@dataclass
class ListJobPortRequest(ApiRequestPort):

    def generate_command(self) -> list[str]:
        return ["npm", "start", "--", "list"]