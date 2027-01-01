from playground.api.application.reset_system.reset_system_request import ResetSystemRequest
from playground.api.ports.application.reset_system_port import ResetSystemPort
from playground.api.ports.executor.executor import Executor


class ResetSystemApi(ResetSystemPort):
    def __init__(self, terminal: Executor):
        self.terminal = terminal

    def reset_system(self, request: ResetSystemRequest) -> bool:
        self.terminal.execute(request.generate_command())
        return True