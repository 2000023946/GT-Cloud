export class API {
    submitJobService;
    getJobService;
    listJobsService;
    stopJobService;
    getJobResourceService;
    getJobLogsService;
    constructor(submitJobService, getJobService, listJobsService, stopJobService, getJobResourceService, getJobLogsService) {
        this.submitJobService = submitJobService;
        this.getJobService = getJobService;
        this.listJobsService = listJobsService;
        this.stopJobService = stopJobService;
        this.getJobResourceService = getJobResourceService;
        this.getJobLogsService = getJobLogsService;
    }
    async submitJob(job) {
        console.log("API: SubmitJob");
        return this.submitJobService.submit(job);
    }
    async getJob(jobId) {
        console.log("API: GetJob");
        return this.getJobService.get(jobId);
    }
    async listJobs() {
        console.log("API: ListJobs");
        return this.listJobsService.list();
    }
    async stopJob(jobId) {
        console.log("API: StopJob");
        return this.stopJobService.stop(jobId);
    }
    async getJobResource(jobId) {
        console.log("API: GetJobResource");
        return this.getJobResourceService.getResource(jobId);
    }
    async getJobLogs(jobId) {
        console.log("API: GetJobLogs");
        return this.getJobLogsService.getLogs(jobId);
    }
}
