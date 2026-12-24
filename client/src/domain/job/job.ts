import { App } from "../app/app.js";
import { JobStatus } from "./job_status.js";
import { NetworkRule } from "../network/network_rule.js";
import { Resource } from "../resource/resource.js";

export interface Job {
    id: string;
    app: App;
    status: JobStatus;
    resources: Resource;
    network: NetworkRule[];
}