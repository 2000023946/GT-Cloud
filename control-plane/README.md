# Control Plane

## Infrastructure bootstrap

`bootstrap.New` constructs the infrastructure for the simplified single-worker MVP:

```go
infra, err := bootstrap.New(bootstrap.Config{
    DataPlaneURL: "http://localhost:8000/data_plane",
    CodeDirectory: "./job",
    HTTPTimeout: 10 * time.Second,
})
if err != nil {
    return err
}
defer infra.Close()
```

Import the module's `bootstrap` package and `time` in the calling application.
Configuration is explicit; Bootstrap does not read environment variables or start
servers. The URL requires an HTTP(S) scheme and excludes credentials, query strings,
and fragments. Construction creates the code directory, without contacting the worker.

The `Bootstrap` interface exposes `DataPlane()`, `ServiceRepository()`, and
`CodeRepository()`. Each getter returns the same initialized instance throughout
the Bootstrap lifetime. Separate Bootstrap instances have separate in-memory service
repositories; this repository is not durable storage. Code files use the configured
directory, with a generated subdirectory per upload.

The concrete implementation owns its HTTP connection pool. After application work
finishes, call `Close()` to release idle outbound connections; repeated calls are safe.
No background goroutines or open repository handles need shutdown. Stored code and
existing directories are retained. Configuration is checked before directory creation;
directory creation is the final fallible initialization step, before long-lived HTTP
resources are constructed. Bootstrap never deletes caller-owned storage on failure.
Directory creation records only directories it successfully creates. If a later
directory creation fails, it removes those directories in reverse order using
`os.Remove`, which refuses nonempty directories. Existing or concurrently created
directories are not recorded for rollback. Cleanup failures are joined with the
original error so callers can diagnose any directories left behind. Successful
initialization retains its directories; `Close()` does not remove stored code.

Use-case construction belongs to the App facade (#83), not Bootstrap (#79). HTTP
handlers, route registration, and server startup remain separate work. Existing adapter
request/response behavior is unchanged; wiring does not establish worker compatibility.

Verification from `control-plane/`:

```text
go test ./...
go test -race -coverprofile=coverage.out ./...
go tool cover -func=coverage.out
```

The control plane maintains desired state and reconciles it with current state.

```text
User / Async Events
        ↓
Reconciliation Queue
        ↓
Deployment Reconciler
        ↓
Deployment Controller
        ↓
Actions
        ↓
Action Executor
   ┌────┴────┐
 Create     Stop
   ↓          ↓
Scheduler   ReplicaRepository
   ↓          ↓
WorkerClient ← Worker
        ↓
    Data Plane
```

The control plane also maintains the platform's global view of running replicas and their network endpoints.

```text
Data Plane
    │
    │ Endpoint
    ▼
Endpoint Registry
    │
    ▼
Endpoint Repository
    ▲
    │
Endpoint Discovery
    │
    ▼
Endpoint Selector
    │
    ▼
DNS Service
```

Persistence stores platform state and artifacts. The reconciliation queue is the fan-in point for user changes, worker failures, autoscaling events, and other state changes.

* **API** — accepts user requests.
* **Persistence** — stores platform state and artifacts.
* **Scheduling/Reconciliation** — converges actual state toward desired state.
* **Worker** — communicates with the data plane.
* **Service Discovery** — maintains and resolves service endpoints.
* **DNS** — exposes service discovery to workloads through normal DNS resolution.

## Structure

```text
control-plane/

├── api/             # API layer
├── applications/    # Use cases / application logic
├── domain/          # Core domain models and rules
├── ports/           # Interfaces between layers
├── docs/            # Architecture diagrams and design documentation
├── bootstrap/       # Application wiring
└── cmd/main/        # Application entry point
```

### Layers

* **`api/`** — Handles external API requests.

* **`applications/`** — Contains use cases and application logic, including reconciliation, endpoint registration, and service discovery.

* **`domain/`** — Contains core platform objects and business rules.

* **`ports/`** — Defines interfaces that application logic uses to communicate with persistence, workers, and other infrastructure.

* **`bootstrap/`** — Wires implementations and dependencies together.

* **`cmd/main/`** — Starts the control-plane application.

* **`docs/`** — Contains architecture diagrams and design documentation.

The control plane follows a dependency-inward design: **application logic depends on interfaces (`ports`), while infrastructure provides their implementations.**
