#!/usr/bin/env node

import fs from "node:fs";
import process from "node:process";
import { start } from "../bootstrap/bootstrap.js";
import path from "node:path";
import { SubmitJobResponse } from "../infrastructure/http_submit_job.js";

async function main() {
    const args = process.argv.slice(2);
    const command = args[0];

    if (!command) {
        console.log("Usage: gtcloud <command> [options]");
        console.log("Commands: list, get <job-id>, stop <job-id>, submit <file>, resources <job-id>, logs <job-id>");
        process.exit(1);
    }

    const api = start();

    switch (command) {
        case "list": {
            try {
                const result = await api.listJobs();

                console.log("\n========== JOBS ==========\n");
                console.log(`HTTP Status: ${result.StatusCode}`);

                if (result.Jobs.length === 0) {
                    console.log("No jobs found.");
                } else {
                    console.table(
                        result.Jobs.map((job) => ({
                            id: job.JobId,
                        }))
                    );
                }

                console.log("\n==========================\n");

            } catch (error) {
                console.error("\n========== LIST JOBS FAILED ==========\n");

                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                try {
                    const response = JSON.parse(errorMessage);

                    console.error(`HTTP Status: ${response.StatusCode ?? "UNKNOWN"}`);
                    console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                    console.error(`Message: ${response.Message || errorMessage}`);
                } catch {
                    console.error(`Message: ${errorMessage}`);
                }

                console.error("\n======================================\n");
                process.exitCode = 1;
            }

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

            try {
                const result = await api.stopJob(jobId);

                if (result.IsError || !result.IsSuccess) {
                    throw new Error(JSON.stringify(result));
                }

                console.log("\n========== STOP JOB SUCCESS ==========\n");
                console.log(`Job ID: ${jobId}`);
                console.log(`HTTP Status: ${result.StatusCode}`);
                console.log("Status: STOPPED");
                console.log(`Message: ${result.Message || "Job stopped successfully."}`);
                console.log("Error: NO");
                console.log(`Error Type: ${result.ErrorType || "NONE"}`);
                console.log("\n======================================\n");

            } catch (error) {
                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                console.error("\n========== STOP JOB FAILED ==========\n");
                console.error(`Job ID: ${jobId}`);

                try {
                    const response: {
                        StatusCode?: number;
                        IsSuccess?: boolean;
                        IsError?: boolean;
                        Message?: string;
                        ErrorType?: string;
                    } = JSON.parse(errorMessage);

                    console.error(`HTTP Status: ${response.StatusCode ?? "UNKNOWN"}`);
                    console.error(`Status: FAILED`);
                    console.error(`Error: YES`);
                    console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                    console.error(`Message: ${response.Message || "Unable to stop job."}`);

                } catch {
                    console.error("HTTP Status: UNKNOWN");
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error(`Message: ${errorMessage}`);
                }

                console.error("\n======================================\n");
                process.exitCode = 1;
            }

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

            try {
                const createdJob = await api.submitJob(jobSpec) as SubmitJobResponse;

                if (createdJob.IsError) {
                    throw new Error(JSON.stringify(createdJob));
                }

                console.log("\n========== SUBMIT JOB SUCCESS ==========\n");
                console.log(`HTTP Status: ${createdJob.StatusCode}`);
                console.log("Status: SUCCESS");
                console.log(`Message: ${createdJob.Message}`);
                console.log("Error: NO");
                console.log(`Error Type: ${createdJob.ErrorType || "NONE"}`);
                console.log("\n========================================\n");

            } catch (error) {
                console.error("\n========== SUBMIT JOB FAILED ==========\n");

                const errorMessage =
                    error instanceof Error ? error.message : String(error);

                try {
                    const response = JSON.parse(errorMessage);

                    console.error(`HTTP Status: ${response.StatusCode ?? "UNKNOWN"}`);
                    console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                    console.error(`Message: ${response.Message || errorMessage}`);
                } catch {
                    console.error(errorMessage);
                }

                console.error("\n=======================================\n");
                process.exitCode = 1;
            }

            break;
        }
        case "resources": {
            const jobId = args[1];

            if (!jobId) {
                console.error("Error: Job ID required. Example: gtcloud resources job-123");
                process.exit(1);
            }

            try {
                const resources = await api.getJobResource(jobId);

                if (resources.IsError) {
                    throw new Error(JSON.stringify(resources));
                }

                console.log("\n========== JOB RESOURCES SUCCESS ==========\n");
                console.log(`Job ID: ${jobId}`);
                console.log(`HTTP Status: ${resources.StatusCode}`);
                console.log(`CPU Used: ${resources.CpuUsed}`);
                console.log(`Memory Used: ${resources.MemoryUsed}`);
                console.log(`Max CPU: ${resources.CpuMax}`);
                console.log(`Max Memory: ${resources.MemoryMax}`);
                console.log("Error: NO");
                console.log(`Error Type: ${resources.ErrorType || "NONE"}`);
                console.log("\n============================================\n");

            } catch (error) {
                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                console.error("\n========== GET JOB RESOURCES FAILED ==========\n");
                console.error(`Job ID: ${jobId}`);

                try {
                    const response: {
                        StatusCode?: number;
                        IsError?: boolean;
                        Message?: string;
                        ErrorType?: string;
                    } = JSON.parse(errorMessage);

                    console.error(`HTTP Status: ${response.StatusCode ?? "UNKNOWN"}`);
                    console.error("Error: YES");
                    console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                    console.error(
                        `Message: ${response.Message || "Unable to retrieve job resources."}`
                    );

                } catch {
                    console.error("HTTP Status: UNKNOWN");
                    console.error("Error: YES");
                    console.error(`Message: ${errorMessage}`);
                }

                console.error("\n===============================================\n");
                process.exitCode = 1;
            }

            break;
        }

        case "logs": {
                const jobId = args[1];

                if (!jobId) {
                    console.error("Error: Job ID required. Example: gtcloud logs job-123");
                    process.exit(1);
                }

                try {
                    const result = await api.getJobLogs(jobId);

                    if (result.IsError) {
                        console.error("\n========== GET JOB LOGS FAILED ==========\n");
                        console.error(`Job ID: ${jobId}`);
                        console.error(`HTTP Status: ${result.StatusCode}`);
                        console.error(`Error Type: ${result.ErrorType || "UNKNOWN"}`);
                        console.error(`Message: ${result.Message || "Unable to retrieve job logs."}`);

                        if (result.Stdout) {
                            console.error(`Stdout:\n${result.Stdout}`);
                        }

                        if (result.Stderr) {
                            console.error(`Stderr:\n${result.Stderr}`);
                        }

                        console.error("\n=========================================\n");
                        process.exitCode = 1;
                        break;
                    }

                    console.log("\n========== GET JOB LOGS SUCCESS ==========\n");
                    console.log(`Job ID: ${jobId}`);
                    console.log(`HTTP Status: ${result.StatusCode}`);
                    console.log(`Message: ${result.Message}`);

                    console.log("\n---------- STDOUT ----------");
                    console.log(result.Stdout || "No stdout available.");

                    console.log("\n---------- STDERR ----------");
                    console.log(result.Stderr || "No stderr available.");

                    console.log("\n==========================================\n");

                } catch (error) {
                    const errorMessage = error instanceof Error
                        ? error.message
                        : String(error);

                    console.error("\n========== GET JOB LOGS FAILED ==========\n");
                    console.error(`Job ID: ${jobId}`);

                    const statusStart = errorMessage.lastIndexOf(" (");
                    const statusEnd = errorMessage.indexOf("): ", statusStart);

                    if (statusStart !== -1 && statusEnd !== -1) {
                        const responseBody = errorMessage.substring(statusEnd + 3);

                        try {
                            const response: {
                                StatusCode?: number;
                                Message?: string;
                                ErrorType?: string;
                                Stdout?: string;
                                Stderr?: string;
                            } = JSON.parse(responseBody);

                            console.error(`HTTP Status: ${response.StatusCode ?? errorMessage.substring(statusStart + 2, statusEnd)}`);
                            console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                            console.error(`Message: ${response.Message || "Unable to retrieve job logs."}`);

                            if (response.Stdout) {
                                console.error(`Stdout:\n${response.Stdout}`);
                            }

                            if (response.Stderr) {
                                console.error(`Stderr:\n${response.Stderr}`);
                            }

                        } catch {
                            console.error(`Message: ${errorMessage}`);
                        }

                    } else {
                        console.error(`Message: ${errorMessage}`);
                    }

                console.error("\n=========================================\n");
                process.exitCode = 1;
            }

            break;
        }

        default:
            console.error(`Unknown command: ${command}`);
            process.exit(1);
    }
}

main().catch((error) => {
    console.error("Error:", error instanceof Error ? error.message : String(error));
    process.exitCode = 1;
});