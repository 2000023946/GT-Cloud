package bootstrap

import (
	"fmt"
	"net/http"
	"net/url"
	"path/filepath"
	"strings"
	"time"

	code_directory "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/code_directory/real"
	code "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/code_repository/real"
	worker "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/real"
	disk "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/disk_manager/real"
	httpadapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/real"
	jsonadapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/real"
	services "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/real"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

type Bootstrap interface {
	DataPlane() application.IDataPlane
	ServiceRepository() repository.IServiceRepository
	CodeRepository() repository.ICodeRepository
}

type Config struct {
	DataPlaneURL  string
	CodeDirectory string
	HTTPTimeout   time.Duration
}

type Infrastructure struct {
	dataPlane         application.IDataPlane
	serviceRepository repository.IServiceRepository
	codeRepository    repository.ICodeRepository
	transport         *http.Transport
}

var _ Bootstrap = (*Infrastructure)(nil)

// New validates configuration before allocating infrastructure
func New(config Config) (*Infrastructure, error) {
	endpoint, err := url.Parse(config.DataPlaneURL)
	if err != nil || endpoint.Hostname() == "" || (endpoint.Scheme != "http" && endpoint.Scheme != "https") || endpoint.User != nil || endpoint.RawQuery != "" || endpoint.Fragment != "" {
		return nil, fmt.Errorf("bootstrap: data-plane URL must be an absolute HTTP(S) URL without credentials, query, or fragment")
	}
	if config.HTTPTimeout <= 0 {
		return nil, fmt.Errorf("bootstrap: HTTP timeout must be positive")
	}
	if strings.TrimSpace(config.CodeDirectory) == "" {
		return nil, fmt.Errorf("bootstrap: code directory is required")
	}
	root, err := filepath.Abs(config.CodeDirectory)
	if err != nil {
		return nil, fmt.Errorf("bootstrap: resolve code directory: %w", err)
	}

	if err := code_directory.CreateCodeDirectory(root, code_directory.LocalDirectoryFS{}); err != nil {
		return nil, fmt.Errorf("bootstrap: initialize code directory %q: %w", root, err)
	}
	diskManager := &disk.DiskManager{}
	jsonAdapter := &jsonadapter.JsonAdapter{}
	transport := &http.Transport{Proxy: http.ProxyFromEnvironment}
	client := &http.Client{Transport: transport, Timeout: config.HTTPTimeout}
	httpAdapter := httpadapter.New(diskManager, client)
	return &Infrastructure{
		dataPlane:         worker.New(strings.TrimRight(endpoint.String(), "/"), jsonAdapter, httpAdapter, diskManager),
		serviceRepository: services.NewServiceRepository(),
		codeRepository:    code.New(diskManager, root),
		transport:         transport,
	}, nil
}

func (b *Infrastructure) DataPlane() application.IDataPlane { return b.dataPlane }
func (b *Infrastructure) ServiceRepository() repository.IServiceRepository {
	return b.serviceRepository
}
func (b *Infrastructure) CodeRepository() repository.ICodeRepository { return b.codeRepository }

// Close releases idle outbound connections after callers have finished using the
// infrastructure. It is safe to call repeatedly; persisted code is retained.
func (b *Infrastructure) Close() error {
	b.transport.CloseIdleConnections()
	return nil
}
