// add later this file but should create the applications and act as like facade for it

use crate::applications::{get_job_logs::{get_job_logs_request::GetJobLogsRequest, get_job_logs_response::GetJobLogsResponse}, get_job_resources::{get_job_resources_request::GetJobResourcesRequest, get_job_resources_response::GetJobResourcesResponse}, get_jobs::get_jobs_response::GetJobsResponse, start_job::{start_job_request::StartJobRequest, start_job_response::StartJobResponse}, stop_job::{stop_job_request::StopJobRequest, stop_job_response::StopJobResponse}};


pub trait IApp: Send + Sync {
    fn start_job(&self, request: StartJobRequest) -> StartJobResponse;
    fn stop_job(&self, request: StopJobRequest) -> StopJobResponse;
    fn get_jobs(&self) -> GetJobsResponse;
    fn get_job_logs(&self, request: GetJobLogsRequest) -> GetJobLogsResponse;
    fn get_job_resources(
        &self,
        request: GetJobResourcesRequest,
    ) -> GetJobResourcesResponse;
    fn reset(&self) -> Result<(), String>;
}