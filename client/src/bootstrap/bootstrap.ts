import { API } from "../api/api.js";

import { GetJobService } from "../application/get_job/get_job.js";
import { ListJobsService } from "../application/list_jobs/list_jobs.js";
import { StopJobService } from "../application/stop_job/stop_job.js";
import { SubmitJobService } from "../application/submit_job/submit_job.js";
import { GetJobResourceService } from "../application/get_job_resource/get_job_resource.js";
import { GetJobLogsService } from "../application/get_job_logs/get_job_logs.js";
import { HttpControlPlane } from "../infrastructure/http_control_plane.js";
import { LocalCodeFileReader } from "../infrastructure/local_code_file_reader.js";

export function start(): API {
    const controlPlane = new HttpControlPlane();
    const fileReader = new LocalCodeFileReader();
    const submitJobService = new SubmitJobService(
        controlPlane,
        fileReader
    );

    const getJobService = new GetJobService(
        controlPlane,
    );

    const listJobsService = new ListJobsService(
        controlPlane,
    );

    const stopJobService = new StopJobService(
        controlPlane,
    );

    const getJobResourceService = new GetJobResourceService(
        controlPlane,
    );

    const getJobLogsService = new GetJobLogsService(
        controlPlane,
    );

    return new API(
        submitJobService,
        getJobService,
        listJobsService,
        stopJobService,
        getJobResourceService,
        getJobLogsService,
        controlPlane
    );
}