# AWS

A distributed cloud execution platform built from scratch.

The repository is organized into three primary components:

```text
aws/

├── client/          # User-facing interfaces
├── control-plane/   # Platform control and orchestration
├── data-plane/      # Workload execution on workers
└── version/         # Version specifications and planned features
```

### Components

* **`client/`** — Provides the user-facing CLI and web interfaces for interacting with the platform.

* **`control-plane/`** — Manages desired state, scheduling, reconciliation, persistence, workers, and service discovery.

* **`data-plane/`** — Runs replicas on workers and manages their execution, resources, and networking.

* **`version/`** — Contains version-specific architecture, requirements, and planned features.

### Documentation

Each component contains its own `README.md` describing its architecture and structure.

Additional architecture diagrams and design documentation are available in the `docs/` directories within each component.

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for contribution guidelines.

## Docker Development and Testing

Docker and Docker Compose are the only project runtimes required on the host.

Build and start the complete application:

```bash
docker compose build
docker compose up -d
```

Services and host ports:

| Service | Host URL | Container network |
|---|---|---|
| Control plane | http://localhost:8080 | `http://control-plane:8080` |
| Data plane | http://localhost:8000 | `http://data-plane:8080` |
| Frontend CLI | - | `frontend` |

Run a frontend CLI command inside the container:

```bash
docker compose exec frontend npm start -- list
docker compose exec frontend npm start -- submit //workspace/playground/workloads/hello_python/job.json
```

Run the complete Playground test suite in a container:

```bash
docker compose --profile test run --rm playground
```

View or stop the environment:

```bash
docker compose logs -f
docker compose down
```

To remove the persisted control-plane code volume as well:

```bash
docker compose down -v
```
