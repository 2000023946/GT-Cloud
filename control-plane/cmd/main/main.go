package main

import (
	"fmt"
	"log"
	"net/http"
	"os"
	"time"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/bootstrap"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/controllers"
)

var (
	listenAndServe = http.ListenAndServe

	bootstrapNew = func(cfg bootstrap.Config) (bootstrap.Bootstrap, error) {
		return bootstrap.New(cfg)
	}
	appNew           = app.New
	jobControllerNew = func(a app.IApp) controllers.IJobController {
		return controllers.NewJobController(a)
	}
)

func startServer(addr string, handler http.Handler) error {
	return listenAndServe(addr, handler)
}

func registerRoutes(mux *http.ServeMux, jobController controllers.IJobController) {
	mux.HandleFunc("POST /jobs", jobController.StartJob)
	mux.HandleFunc("DELETE /jobs/{id}", jobController.StopJob)
	mux.HandleFunc("GET /jobs", jobController.GetJobs)
	mux.HandleFunc("GET /jobs/{id}/logs", jobController.GetJobLogs)
	mux.HandleFunc("GET /jobs/{id}/resources", jobController.GetJobResources)
}

func getEnvOrDefault(key, fallback string) string {
	if val := os.Getenv(key); val != "" {
		return val
	}
	return fallback
}

func run() error {
	config := bootstrap.Config{
		DataPlaneURL:  getEnvOrDefault("DATA_PLANE_URL", "http://localhost:8081"),
		CodeDirectory: getEnvOrDefault("CODE_DIRECTORY", "./code_storage"),
		HTTPTimeout:   10 * time.Second,
	}

	infras, err := bootstrapNew(config)
	if err != nil {
		return fmt.Errorf("failed to bootstrap application: %w", err)
	}

	application := appNew(infras)
	jobController := jobControllerNew(application)

	mux := http.NewServeMux()
	registerRoutes(mux, jobController)

	addr := getEnvOrDefault("PORT", ":8080")
	if err := startServer(addr, mux); err != nil {
		return fmt.Errorf("server failed: %w", err)
	}

	return nil
}

func main() {
	if err := run(); err != nil {
		log.Fatalf("%v", err)
	}
}
