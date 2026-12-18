export class StopJobService {
    controlPlane;
    constructor(controlPlane) {
        this.controlPlane = controlPlane;
    }
    async stop(jobId) {
        return this.controlPlane.stopJob(jobId);
    }
}
