export class GetJobResourceService {
    controlPlane;
    constructor(controlPlane) {
        this.controlPlane = controlPlane;
    }
    async getResource(jobId) {
        if (!jobId) {
            throw new Error("Job ID is required");
        }
        return this.controlPlane.getJobResource(jobId);
    }
}
