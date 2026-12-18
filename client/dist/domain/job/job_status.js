export var JobStatus;
(function (JobStatus) {
    JobStatus["SUBMITTED"] = "SUBMITTED";
    JobStatus["QUEUED"] = "QUEUED";
    JobStatus["SCHEDULED"] = "SCHEDULED";
    JobStatus["RUNNING"] = "RUNNING";
    JobStatus["COMPLETED"] = "COMPLETED";
    JobStatus["FAILED"] = "FAILED";
    JobStatus["CANCELLED"] = "CANCELLED";
})(JobStatus || (JobStatus = {}));
