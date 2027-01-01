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
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/globals"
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
	log.Println("[HTTP] Starting server...")
	log.Println("[HTTP] Listening address:", addr)

	return listenAndServe(addr, handler)
}

func registerRoutes(mux *http.ServeMux, jobController controllers.IJobController) {
	log.Println("[HTTP] Registering routes...")

	mux.HandleFunc("POST /jobs", jobController.StartJob)
	log.Println("[HTTP] Registered POST /jobs")

	mux.HandleFunc("DELETE /jobs/{id}", jobController.StopJob)
	log.Println("[HTTP] Registered DELETE /jobs/{id}")

	mux.HandleFunc("DELETE /jobs/", jobController.StopJob)
	log.Println("[HTTP] Registered DELETE /jobs/ (missing job id)")

	mux.HandleFunc("GET /jobs", jobController.GetJobs)
	log.Println("[HTTP] Registered GET /jobs")

	mux.HandleFunc("GET /jobs/{id}/logs", jobController.GetJobLogs)
	log.Println("[HTTP] Registered GET /jobs/{id}/logs")

	mux.HandleFunc("GET /jobs/{id}/resources", jobController.GetJobResources)
	log.Println("[HTTP] Registered GET /jobs/{id}/resources")

	mux.HandleFunc("DELETE /jobs/clean", jobController.Clean)
	log.Println("[HTTP] Registered DELETE /jobs/clean")

	log.Println("[HTTP] All routes registered successfully")
}

func getEnvOrDefault(key, fallback string) string {
	if val := os.Getenv(key); val != "" {
		log.Printf("[Config] %s=%s\n", key, val)
		return val
	}

	log.Printf("[Config] %s not set; using default: %s\n", key, fallback)
	return fallback
}

func run() error {
	log.Println("======================================")
	log.Println("       GT-Cloud Control Plane")
	log.Println("======================================")

	log.Println("[Bootstrap] Loading configuration...")

	config := bootstrap.Config{
		DataPlaneURL:  getEnvOrDefault("DATA_PLANE_URL", globals.DataPlaneUrl),
		CodeDirectory: getEnvOrDefault("CODE_DIRECTORY", "./code_storage"),
		HTTPTimeout:   10 * time.Second,
	}

	log.Println("[Bootstrap] Configuration loaded")
	log.Println("[Bootstrap] Data Plane URL:", config.DataPlaneURL)
	log.Println("[Bootstrap] Code Directory:", config.CodeDirectory)
	log.Println("[Bootstrap] HTTP Timeout:", config.HTTPTimeout)

	log.Println("[Bootstrap] Initializing infrastructure...")

	infras, err := bootstrapNew(config)
	if err != nil {
		return fmt.Errorf("failed to bootstrap application: %w", err)
	}

	log.Println("[Bootstrap] Infrastructure initialized successfully")

	log.Println("[Application] Initializing application...")

	application := appNew(infras)

	log.Println("[Application] Application initialized successfully")

	log.Println("[Controller] Initializing job controller...")

	jobController := jobControllerNew(application)

	log.Println("[Controller] Job controller initialized successfully")

	mux := http.NewServeMux()

	registerRoutes(mux, jobController)

	handler := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		log.Println("\n========== INCOMING HTTP REQUEST ==========")
		log.Println("[HTTP] Method:", r.Method)
		log.Println("[HTTP] URL:", r.URL.String())
		log.Println("[HTTP] Path:", r.URL.Path)
		log.Println("[HTTP] RawPath:", r.URL.RawPath)
		log.Println("[HTTP] RequestURI:", r.RequestURI)
		log.Println("[HTTP] Host:", r.Host)
		log.Println("[HTTP] Remote Address:", r.RemoteAddr)
		log.Println("[HTTP] Content-Type:", r.Header.Get("Content-Type"))

		log.Println("[HTTP] Headers:")
		for key, values := range r.Header {
			for _, value := range values {
				log.Printf("  %s: %s\n", key, value)
			}
		}

		log.Println("========== END INCOMING HTTP REQUEST ==========")

		mux.ServeHTTP(w, r)
	})

	addr := getEnvOrDefault("PORT", ":8080")

	log.Println("======================================")
	log.Println("[HTTP] Control Plane is starting")
	log.Println("[HTTP] API address: http://localhost" + addr)
	log.Println("[HTTP] Waiting for incoming requests...")
	log.Println("======================================")

	if err := startServer(addr, handler); err != nil {
		return fmt.Errorf("server failed: %w", err)
	}

	return nil
}

func main() {
	log.Println("[Main] Starting GT-Cloud Control Plane")

	if err := run(); err != nil {
		log.Fatalf("[Main] Control Plane failed: %v", err)
	}
}
