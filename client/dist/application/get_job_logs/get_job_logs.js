export class GetJobLogsService {
    controlPlane;
    constructor(controlPlane) {
        this.controlPlane = controlPlane;
    }
    async getLogs(jobId) {
        if (!jobId) {
            throw new Error("Job ID is required");
        }
        return this.controlPlane.getJobLogs(jobId);
    }
}
