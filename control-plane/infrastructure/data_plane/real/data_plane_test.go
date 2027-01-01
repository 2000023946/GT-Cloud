package data_plane

import (
	"errors"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	disk_manager "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/disk_manager/mock"
	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestNewDataPlane(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	jsonAdapter := &json_adapter.MockJsonAdapter{}
	diskManager := &disk_manager.MockDiskManager{}

	dataPlane := New(
		"http://localhost:8000",
		jsonAdapter,
		httpAdapter,
		diskManager,
	)

	if dataPlane == nil {
		t.Fatal("expected DataPlane instance, got nil")
	}

	if dataPlane.startJob == nil {
		t.Error("expected startJob to be initialized")
	}

	if dataPlane.getJobLogs == nil {
		t.Error("expected getJobLogs to be initialized")
	}

	if dataPlane.getJobResources == nil {
		t.Error("expected getJobResources to be initialized")
	}

	if dataPlane.getAllJobs == nil {
		t.Error("expected getAllJobs to be initialized")
	}

	if dataPlane.deleteJob == nil {
		t.Error("expected deleteJob to be initialized")
	}

	if dataPlane.deleteAllJobs == nil {
		t.Error("expected deleteAllJobs to be initialized")
	}
}

func TestDataPlaneStartJob(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.PostMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
	}

	diskManager := &disk_manager.MockDiskManager{}
	diskManager.ReadFileMethod.ReturnValue = []byte("print('hello')")

	dataPlane := New(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
		diskManager,
	)

	job := service.Service{
		ID:   "job-123",
		Name: "hello-python",
		Resources: resource.Resource{
			CPU:    1,
			Memory: 512,
		},
		App: app.App{
			CodePath: "hello.py",
			Command:  "python3 hello.py",
		},
	}

	err := dataPlane.StartJob(job)

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !httpAdapter.PostMethod.Called {
		t.Fatal("expected HTTP Post to be called")
	}
}

func TestDataPlaneGetJobLogs(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"is_error":false,"message":"","stdout":"hello","stderr":"","error":null}`),
	}

	dataPlane := New(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
		&disk_manager.MockDiskManager{},
	)

	result, err := dataPlane.GetJobLogs("job-123")

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	expected := job_logs.JobLogs{
		Stdout: "hello",
		Stderr: "",
	}

	if result != expected {
		t.Errorf("expected logs %+v, got %+v", expected, result)
	}
}

func TestDataPlaneGetJobResources(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"cpu_usage":1.5,"memory_usage":512,"is_error":false,"message":"","error":null}`),
	}

	dataPlane := New(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
		&disk_manager.MockDiskManager{},
	)

	result, err := dataPlane.GetJobResources("job-123")

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	expected := resource.Resource{
		CPU:    1.5,
		Memory: 512,
	}

	if result != expected {
		t.Errorf("expected resources %+v, got %+v", expected, result)
	}
}

func TestDataPlaneGetAllJobs(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"jobs":["job-123","job-456"],"is_error":false,"message":"","error":null}`),
	}

	dataPlane := New(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
		&disk_manager.MockDiskManager{},
	)

	result, err := dataPlane.GetAllJobs()

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if len(result) != 2 {
		t.Fatalf("expected 2 jobs, got %d", len(result))
	}

	if result[0].ID != "job-123" {
		t.Errorf("expected first job ID job-123, got %s", result[0].ID)
	}

	if result[1].ID != "job-456" {
		t.Errorf("expected second job ID job-456, got %s", result[1].ID)
	}
}

func TestDataPlaneDeleteJob(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.ReturnValue = application.HttpResponse{
		StatusCode: 204,
	}

	dataPlane := New(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
		&disk_manager.MockDiskManager{},
	)

	err := dataPlane.DeleteJob("job-123")

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !httpAdapter.DeleteMethod.Called {
		t.Fatal("expected HTTP Delete to be called")
	}
}

func TestDataPlaneDeleteAllJobs(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
	}

	dataPlane := New(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
		&disk_manager.MockDiskManager{},
	)

	err := dataPlane.DeleteAllJobs()

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !httpAdapter.DeleteMethod.Called {
		t.Fatal("expected HTTP Delete to be called")
	}

	if httpAdapter.DeleteMethod.CallCount != 1 {
		t.Errorf("expected HTTP Delete to be called once, got %d", httpAdapter.DeleteMethod.CallCount)
	}

	if len(httpAdapter.DeleteMethod.Inputs) != 1 {
		t.Fatalf("expected one HTTP Delete input, got %d", len(httpAdapter.DeleteMethod.Inputs))
	}

	expectedURL := "http://localhost:8000/reset"

	if httpAdapter.DeleteMethod.Inputs[0] != expectedURL {
		t.Errorf("expected URL %s, got %v", expectedURL, httpAdapter.DeleteMethod.Inputs[0])
	}
}

func TestDataPlanePropagatesErrors(t *testing.T) {
	t.Run("StartJob", func(t *testing.T) {
		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.PostMethod.Err = errors.New("connection refused")

		diskManager := &disk_manager.MockDiskManager{}
		diskManager.ReadFileMethod.ReturnValue = []byte("print('hello')")

		dataPlane := New(
			"http://localhost:8000",
			&json_adapter.MockJsonAdapter{},
			httpAdapter,
			diskManager,
		)

		err := dataPlane.StartJob(service.Service{})

		if err == nil {
			t.Fatal("expected StartJob error")
		}
	})

	t.Run("GetJobLogs", func(t *testing.T) {
		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.Err = errors.New("connection refused")

		dataPlane := New(
			"http://localhost:8000",
			&json_adapter.MockJsonAdapter{},
			httpAdapter,
			&disk_manager.MockDiskManager{},
		)

		_, err := dataPlane.GetJobLogs("job-123")

		if err == nil {
			t.Fatal("expected GetJobLogs error")
		}
	})

	t.Run("GetJobResources", func(t *testing.T) {
		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.Err = errors.New("connection refused")

		dataPlane := New(
			"http://localhost:8000",
			&json_adapter.MockJsonAdapter{},
			httpAdapter,
			&disk_manager.MockDiskManager{},
		)

		_, err := dataPlane.GetJobResources("job-123")

		if err == nil {
			t.Fatal("expected GetJobResources error")
		}
	})

	t.Run("GetAllJobs", func(t *testing.T) {
		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.Err = errors.New("connection refused")

		dataPlane := New(
			"http://localhost:8000",
			&json_adapter.MockJsonAdapter{},
			httpAdapter,
			&disk_manager.MockDiskManager{},
		)

		_, err := dataPlane.GetAllJobs()

		if err == nil {
			t.Fatal("expected GetAllJobs error")
		}
	})

	t.Run("DeleteJob", func(t *testing.T) {
		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.DeleteMethod.Err = errors.New("connection refused")

		dataPlane := New(
			"http://localhost:8000",
			&json_adapter.MockJsonAdapter{},
			httpAdapter,
			&disk_manager.MockDiskManager{},
		)

		err := dataPlane.DeleteJob("job-123")

		if err == nil {
			t.Fatal("expected DeleteJob error")
		}
	})

	t.Run("DeleteAllJobs", func(t *testing.T) {
		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.DeleteMethod.Err = errors.New("connection refused")

		dataPlane := New(
			"http://localhost:8000",
			&json_adapter.MockJsonAdapter{},
			httpAdapter,
			&disk_manager.MockDiskManager{},
		)

		err := dataPlane.DeleteAllJobs()

		if err == nil {
			t.Fatal("expected DeleteAllJobs error")
		}
	})
}
