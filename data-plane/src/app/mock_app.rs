use crate::{
    app::i_app::IApp,
    applications::{
        get_job_logs::{
            get_job_logs_request::GetJobLogsRequest,
            get_job_logs_response::{
                GetJobLogsError,
                GetJobLogsResponse,
            },
        },
        get_job_resources::{
            get_job_resources_request::GetJobResourcesRequest,
            get_job_resources_response::{
                GetJobResourcesError,
                GetJobResourcesResponse,
            },
        },
        get_jobs::get_jobs_response::{
            GetJobsError,
            GetJobsResponse,
        },
        start_job::{
            start_job_request::StartJobRequest,
            start_job_response::{
                StartJobError,
                StartJobResponse,
            },
        },
        stop_job::{
            stop_job_request::StopJobRequest,
            stop_job_response::{
                StopJobError,
                StopJobResponse,
            },
        },
    },
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MockResponse {
    Success,

    // Start job failures
    JobCreationFailed,
    CodeRepositoryFailed,
    ResourceConfigurationFailed,
    RuntimeConfigurationFailed,
    RuntimeStartFailed,
    GetPidFailed,
    ResourceStartFailed,

    // Stop job failures
    JobNotFound,
    RuntimeSystemError,
    RuntimeCleanupFailed,
    ResourceStopFailed,
    CodeDeletionFailed,

    // Get jobs failures
    RuntimeRetrievalFailed,

    // Get job logs failures
    DirectoryCreationFailed,
    StderrRetrievalFailed,
    StdoutRetrievalFailed,

    // Get job resources failures
    CpuRetrievalFailed,
    MemoryRetrievalFailed,

    // Delete all jobs failures
    DeleteAllJobsFailed,
}

pub struct MockApp {
    pub response: MockResponse,
}

impl MockApp {
    pub fn new(response: MockResponse) -> Self {
        Self { response }
    }
}

impl IApp for MockApp {
    fn start_job(&self, _: StartJobRequest) -> StartJobResponse {
        match self.response {
            MockResponse::Success => {
                StartJobResponse::create_success("Mock job started".to_string())
            }
            MockResponse::JobCreationFailed => {
                StartJobResponse::create_error(
                    StartJobError::JobCreationFailed(
                        "Mock job creation failure".to_string(),
                    ),
                )
            }
            MockResponse::CodeRepositoryFailed => {
                StartJobResponse::create_error(
                    StartJobError::CodeRepositoryFailed(
                        "Mock code repository failure".to_string(),
                    ),
                )
            }
            MockResponse::ResourceConfigurationFailed => {
                StartJobResponse::create_error(
                    StartJobError::ResourceConfigurationFailed(
                        "Mock resource configuration failure".to_string(),
                    ),
                )
            }
            MockResponse::RuntimeConfigurationFailed => {
                StartJobResponse::create_error(
                    StartJobError::RuntimeConfigurationFailed(
                        "Mock runtime configuration failure".to_string(),
                    ),
                )
            }
            MockResponse::RuntimeStartFailed => {
                StartJobResponse::create_error(
                    StartJobError::RuntimeStartFailed(
                        "Mock runtime start failure".to_string(),
                    ),
                )
            }
            MockResponse::GetPidFailed => {
                StartJobResponse::create_error(
                    StartJobError::GetPidFailed(
                        "Mock PID retrieval failure".to_string(),
                    ),
                )
            }
            MockResponse::ResourceStartFailed => {
                StartJobResponse::create_error(
                    StartJobError::ResourceStartFailed(
                        "Mock resource start failure".to_string(),
                    ),
                )
            }
            _ => panic!("MockResponse does not represent a start job outcome"),
        }
    }

    fn stop_job(&self, _: StopJobRequest) -> StopJobResponse {
        match self.response {
            MockResponse::Success => {
                StopJobResponse::create_success("Mock job stopped".to_string())
            }
            MockResponse::JobNotFound => {
                StopJobResponse::create_error(
                    StopJobError::JobNotFound("Mock job not found".to_string()),
                )
            }
            MockResponse::RuntimeSystemError => {
                StopJobResponse::create_error(
                    StopJobError::RuntimeSystemError(
                        "Mock runtime system error".to_string(),
                    ),
                )
            }
            MockResponse::RuntimeCleanupFailed => {
                StopJobResponse::create_error(
                    StopJobError::RuntimeCleanupFailed(
                        "Mock runtime cleanup failure".to_string(),
                    ),
                )
            }
            MockResponse::ResourceStopFailed => {
                StopJobResponse::create_error(
                    StopJobError::ResourceStopFailed(
                        "Mock resource stop failure".to_string(),
                    ),
                )
            }
            MockResponse::CodeDeletionFailed => {
                StopJobResponse::create_error(
                    StopJobError::CodeDeletionFailed(
                        "Mock code deletion failure".to_string(),
                    ),
                )
            }
            _ => panic!("MockResponse does not represent a stop job outcome"),
        }
    }

    fn get_jobs(&self) -> GetJobsResponse {
        match self.response {
            MockResponse::Success => {
                GetJobsResponse::create_success(vec!["job-1".to_string()])
            }
            MockResponse::RuntimeRetrievalFailed => {
                GetJobsResponse::create_error(
                    GetJobsError::RuntimeRetrievalFailed(
                        "Mock runtime retrieval failure".to_string(),
                    ),
                )
            }
            _ => panic!("MockResponse does not represent a get jobs outcome"),
        }
    }

    fn get_job_logs(&self, _: GetJobLogsRequest) -> GetJobLogsResponse {
        match self.response {
            MockResponse::Success => {
                GetJobLogsResponse::create_success(
                    "Mock stdout".to_string(),
                    "Mock stderr".to_string(),
                )
            }
            MockResponse::DirectoryCreationFailed => {
                GetJobLogsResponse::create_error(
                    GetJobLogsError::DirectoryCreationFailed(
                        "Mock directory creation failure".to_string(),
                    ),
                )
            }
            MockResponse::StderrRetrievalFailed => {
                GetJobLogsResponse::create_error(
                    GetJobLogsError::StderrRetrievalFailed(
                        "Mock stderr retrieval failure".to_string(),
                    ),
                )
            }
            MockResponse::StdoutRetrievalFailed => {
                GetJobLogsResponse::create_error(
                    GetJobLogsError::StdoutRetrievalFailed(
                        "Mock stdout retrieval failure".to_string(),
                    ),
                )
            }
            _ => panic!("MockResponse does not represent a get job logs outcome"),
        }
    }

    fn get_job_resources(
        &self,
        _: GetJobResourcesRequest,
    ) -> GetJobResourcesResponse {
        match self.response {
            MockResponse::Success => {
                GetJobResourcesResponse::create_success(50.0, 1024.0)
            }
            MockResponse::CpuRetrievalFailed => {
                GetJobResourcesResponse::create_error(
                    GetJobResourcesError::CpuRetrievalFailed(
                        "Mock CPU retrieval failure".to_string(),
                    ),
                )
            }
            MockResponse::MemoryRetrievalFailed => {
                GetJobResourcesResponse::create_error(
                    GetJobResourcesError::MemoryRetrievalFailed(
                        "Mock memory retrieval failure".to_string(),
                    ),
                )
            }
            _ => panic!("MockResponse does not represent a get job resources outcome"),
        }
    }

    fn reset(&self) -> Result<(), String> {
        match self.response {
            MockResponse::Success => Ok(()),
            MockResponse::DeleteAllJobsFailed => {
                Err("Mock delete all jobs failure".to_string())
            }
            _ => panic!("MockResponse does not represent a delete all jobs outcome"),
        }
    }
}