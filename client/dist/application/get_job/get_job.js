export class GetJobService {
    controlPlane;
    constructor(controlPlane) {
        this.controlPlane = controlPlane;
    }
    async get(jobId) {
        return this.controlPlane.getJob(jobId);
    }
}
