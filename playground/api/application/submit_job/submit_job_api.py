from playground.api.application.submit_job.submit_job_request import SubmitJobRequest
from playground.api.application.submit_job.submit_job_response import SubmitJobResponse
from playground.api.ports.executor.executor import Executor
from playground.api.ports.application.submit_job_port import SubmitJobPort
from playground.api.ports.terminal_reader.submit_job_terminal_reader_port import SubmitJobTerminalReaderPort


class SubmitJobApi(SubmitJobPort):
    def __init__(self, executor_port: Executor, terminal_reader_port: SubmitJobTerminalReaderPort):
        self.executor_port = executor_port
        self.terminal_reader_port = terminal_reader_port

    def submit_job(self, request: SubmitJobRequest) -> SubmitJobResponse:
        if not self.executor_port.is_running():
            return SubmitJobResponse.executor_not_running()
        
     
        
        command = request.generate_command()

        result = self.executor_port.execute(command)
        print("\n========== RAW EXECUTOR RESULT ==========")
        print("Return Code:", result.return_code)
        print("Success:", result.is_success)
        print("STDOUT:")
        print(result.stdout)
        print("STDERR:")
        print(result.stderr)

        response = self.terminal_reader_port.read(result)
        return response