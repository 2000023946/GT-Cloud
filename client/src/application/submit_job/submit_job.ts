import { Job } from "../../domain/job/job.js";
import { SubmitJobResponse } from "../../infrastructure/http_submit_job.js";
import { CodeFileReader } from "../../ports/code_file_reader.js";
import { ControlPlane } from "../../ports/control_plane.js";

export class SubmitJobService {
    constructor(
        private readonly controlPlane: ControlPlane,
        private readonly fileReader: CodeFileReader
    ) {}

    async submit(job: Job): Promise<SubmitJobResponse> {
        // read the file
        let file = await this.fileReader.readFile(job.app.codePath);
        return this.controlPlane.submitJob(job, file);
    }
}