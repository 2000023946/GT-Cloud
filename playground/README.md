# GT-Cloud Playground

The GT-Cloud Playground lets you experiment with the platform by creating and submitting your own workloads.

You can use the playground to:
- Create and run your own applications.
- Submit jobs to GT-Cloud.
- View all submitted jobs.
- Monitor CPU and memory usage.
- Retrieve application logs, including errors.
- Stop running jobs.

## 1. Prerequisites

The supported development workflow requires only Docker and Docker Compose. Python,
Node.js, npm, Docker CLI, and project dependencies are provided by the containers.

From the repository root, build and start the services:

```bash
docker compose build
docker compose up -d
```

Run all Playground integration tests without installing Python or Node locally:

```bash
docker compose --profile test run --rm playground
```

Run a Playground utility inside the container:

```bash
docker compose exec frontend npm start -- list
docker compose --profile test run --rm playground python3 get_jobs.py
docker compose --profile test run --rm playground python3 start_job.py workloads/hello_python
docker compose --profile test run --rm playground python3 get_job_logs.py <job-id>
docker compose --profile test run --rm playground python3 get_job_resources.py <job-id>
docker compose --profile test run --rm playground python3 stop_job.py <job-id>
```
## 2. Start GT-Cloud

GT-Cloud uses Docker Compose to start both the Go control plane and Rust data plane together.

Before starting GT-Cloud, make sure Docker is installed and running.

From the repository root, build the Docker images:

```bash
cd data-plane
docker build -f Dockerfile.run -t gt-cloud-data-plane .

cd ../control-plane
docker build -t gt-cloud-control-plane .

cd ..
```

Start both services using Docker Compose:

```bash
docker compose up
```

Alternatively, run the services in the background:

```bash
docker compose up -d
```

Docker Compose starts both services:

| Service | Host Port | Purpose |
|---|---:|---|
| Go Control Plane | 8080 | Handles API requests and job management. |
| Rust Data Plane | 8000 | Executes workloads and manages resources. |

**Both services must be running before proceeding with the playground.**

To view service logs:

```bash
docker compose logs -f
```

To stop both services:

```bash
docker compose down
```

You no longer need to open separate terminals or manually start each service. Docker Compose manages both services together.

## 3. Create Your Own Workload

You can create your own workloads and submit them to GT-Cloud.

Each workload needs its own directory containing:

1. Your application source code.
2. A `job.json` configuration file.

For example, create a new directory under `workloads/`:

```text
playground/
└── workloads/
    └── my_workload/
        ├── hello.py
        └── job.json
```

### Step 1: Write Your Application

Create `hello.py`:

```python
import time

print("Hello from my GT-Cloud workload!", flush=True)

for i in range(5):
    print(f"Running task {i + 1}", flush=True)
    time.sleep(1)

print("Workload completed!", flush=True)
```

Your workload can be any application that GT-Cloud supports executing, provided the required runtime and dependencies are available in its execution environment.

### Step 2: Create Your Job Configuration

Create `job.json` in the same directory:

```json
{
  "id": "my-job-001",
  "app": {
    "id": "my-workload",
    "codePath": "../playground/workloads/my_workload/hello.py",
    "command": "python3 hello.py"
  },
  "status": "PENDING",
  "resources": {
    "cpu": 1,
    "memory": 512
  },
  "network": []
}
```

Configuration fields:

| Field | Description |
|---|---|
| `id` | Unique identifier for the job. |
| `app.id` | Application identifier. |
| `app.codePath` | Path to your application source file. |
| `app.command` | Command used to execute the application. |
| `status` | Initial job status. |
| `resources.cpu` | CPU resource allocation. |
| `resources.memory` | Memory resource allocation. |
| `network` | Network configuration for the job. |

Make sure the `codePath` points to your workload's source file and the command matches the application you want to execute.

## 4. Submit Your Workload

Open a third terminal and navigate to the playground directory:

```bash
cd playground
```

Submit your workload by passing its directory to `start_job.py`:

```bash
python3 start_job.py workloads/my_workload
```

The script reads the workload's `job.json` and submits it through the GT-Cloud TypeScript client.

The response includes information about the submitted job, including its job ID.

**Save the job ID.** You will need it to retrieve logs, inspect resources, and stop the job.

## 5. Manage Your Jobs

The playground provides Python utilities for interacting with submitted jobs.

Run these commands from the `playground/` directory.

### Get All Jobs

```bash
python3 get_jobs.py
```

Retrieves the jobs currently managed by GT-Cloud.

### Get Job Logs

```bash
python3 get_job_logs.py <job_id>
```

Retrieves the application's captured output:

- `stdout`: Normal application output.
- `stderr`: Error output.

For example:

```bash
python3 get_job_logs.py my-job-001
```

### Get Job Resources

```bash
python3 get_job_resources.py <job_id>
```

Retrieves resource usage information for the specified job, including CPU and memory.

For example:

```bash
python3 get_job_resources.py my-job-001
```

### Stop a Job

```bash
python3 stop_job.py <job_id>
```

Stops the specified running job.

For example:

```bash
python3 stop_job.py my-job-001
```

## 6. Python Playground Utilities

| File | Purpose |
|---|---|
| `start_job.py` | Submits a workload using its `job.json` configuration. |
| `get_jobs.py` | Retrieves all jobs managed by GT-Cloud. |
| `get_job_logs.py` | Retrieves stdout and stderr for a specified job. |
| `get_job_resources.py` | Retrieves CPU and memory usage for a specified job. |
| `stop_job.py` | Stops a specified job. |

These scripts use the TypeScript client to communicate with the Go control plane. They provide convenient commands for experimenting with GT-Cloud without manually constructing HTTP requests.

## 7. Example Workflow

A complete playground session might look like this:

1. Start the Go control plane.
2. Build and start the Rust data plane.
3. Create a workload and its `job.json`.
4. Submit the workload using `start_job.py`.
5. Retrieve the job list using `get_jobs.py`.
6. Monitor its resource usage using `get_job_resources.py`.
7. Inspect its output using `get_job_logs.py`.
8. Stop the job using `stop_job.py`.

You can repeat this process with different workloads to experiment with GT-Cloud's job execution, resource management, and logging capabilities.

## Notes

- Run playground commands from the `playground/` directory so relative workload paths resolve as expected.
- Use a unique job ID for each submission.
- Both the Go control plane and Rust data plane must remain running while interacting with GT-Cloud.
- The Rust data plane currently uses privileged Docker execution for its cgroup-based resource management.
- Jobs that run indefinitely, such as the `loop` workload, must be stopped manually.