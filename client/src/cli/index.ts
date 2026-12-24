#!/usr/bin/env node
import fs from "node:fs";
import process from "node:process";
import { start } from "../bootstrap/bootstrap.js";
import path from "node:path";

async function main() {
    const args = process.argv.slice(2);
    const command = args[0];

    if (!command) {
        console.log("Usage: gtcloud <command> [options]");
        console.log("Commands: list, get <job-id>, stop <job-id>, submit <file>");
        process.exit(1);
    }

    const api = start();

    switch (command) {
        case "list": {
            const jobs = await api.listJobs();
            console.table(jobs);
            break;
        }
        case "get": {
            const jobId = args[1];
            if (!jobId) {
                console.error("Error: Job ID required. Example: gtcloud get job-123");
                process.exit(1);
            }
            const job = await api.getJob(jobId);
            console.log(JSON.stringify(job, null, 2));
            break;
        }
        case "stop": {
            const jobId = args[1];
            if (!jobId) {
                console.error("Error: Job ID required. Example: gtcloud stop job-123");
                process.exit(1);
            }
            await api.stopJob(jobId);
            console.log(`Stopped job: ${jobId}`);
            break;
        }
        case "submit": {
            const filePath = args[1];

            if (!filePath) {
                console.error("Error: Manifest file required. Example: gtcloud submit job.json");
                process.exit(1);
            }

            const absoluteManifestPath = path.resolve(filePath);
            const manifestDirectory = path.dirname(absoluteManifestPath);

            const rawData = fs.readFileSync(absoluteManifestPath, "utf-8");
            const jobSpec = JSON.parse(rawData);

            jobSpec.app.codePath = path.resolve(
                manifestDirectory,
                jobSpec.app.codePath
            );

            const createdJob = await api.submitJob(jobSpec);

            console.log("Submitted job:", JSON.stringify(createdJob, null, 2));
            break;
        }
        case "resources": {
            const jobId = args[1];
            if (!jobId) {
                console.error("Error: Job ID required. Example: gtcloud resources job-123");
                process.exit(1);
            }
            const resources = await api.getJobResource(jobId);
            console.log(JSON.stringify(resources, null, 2));
            break;
        }
        case "logs": {
            const jobId = args[1];
            if (!jobId) {
                console.error("Error: Job ID required. Example: gtcloud logs job-123");
                process.exit(1);
            }
            const logs = await api.getJobLogs(jobId);
            console.log(logs.join("\n"));
            break;
        }
        default:
            console.error(`Unknown command: ${command}`);
            process.exit(1);
    }
}

main().catch((err) => {
    console.error("Error:", err.message);
    process.exit(1);
});