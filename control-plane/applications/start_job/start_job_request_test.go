package start_job

import (
	"testing"

	file "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/file/mock"
)

func TestStartJobRequest_IsValid(t *testing.T) {
	tests := []struct {
		name    string
		request StartJobRequest
		wantErr bool
	}{
		{
			name: "valid request",
			request: StartJobRequest{
				Name:           "test-job",
				StartCommand:   "go run main.go",
				CodeFile:       func() *file.MockCodeFile { f := file.CreateMockCodeFile("main.go", 100); return &f }(),
				CpuResource:    2,
				MemoryResource: 512,
			},
			wantErr: false,
		},
		{
			name: "empty name",
			request: StartJobRequest{
				Name:         "",
				StartCommand: "go run main.go",
				CodeFile:     func() *file.MockCodeFile { f := file.CreateMockCodeFile("main.go", 100); return &f }(),
			},
			wantErr: true,
		},
		{
			name: "empty start command",
			request: StartJobRequest{
				Name:         "test-job",
				StartCommand: "",
				CodeFile:     func() *file.MockCodeFile { f := file.CreateMockCodeFile("main.go", 100); return &f }(),
			},
			wantErr: true,
		},
		{
			name: "nil code file",
			request: StartJobRequest{
				Name:         "test-job",
				StartCommand: "go run main.go",
				CodeFile:     nil,
			},
			wantErr: true,
		},
		{
			name: "empty code file",
			request: StartJobRequest{
				Name:         "test-job",
				StartCommand: "go run main.go",
				CodeFile:     func() *file.MockCodeFile { f := file.CreateMockCodeFile("main.go", 0); return &f }(),
			},
			wantErr: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			err := tt.request.IsValid()

			if tt.wantErr {
				if err == nil {
					t.Fatal("expected an error, got nil")
				}
			} else {
				if err != nil {
					t.Fatalf("expected no error, got: %v", err)
				}
			}
		})
	}
}
