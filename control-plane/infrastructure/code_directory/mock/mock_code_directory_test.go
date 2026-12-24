package code_directory

import (
	"errors"
	"os"
	"testing"
	"time"
)

type fakeFileInfo struct {
	name  string
	isDir bool
}

func (f fakeFileInfo) Name() string       { return f.name }
func (f fakeFileInfo) Size() int64        { return 0 }
func (f fakeFileInfo) Mode() os.FileMode  { return 0755 }
func (f fakeFileInfo) ModTime() time.Time { return time.Time{} }
func (f fakeFileInfo) IsDir() bool        { return f.isDir }
func (f fakeFileInfo) Sys() any           { return nil }

func TestMockDirectoryFS_Stat(t *testing.T) {
	m := &MockDirectoryFS{}
	expectedInfo := fakeFileInfo{name: "code", isDir: true}
	expectedErr := errors.New("stat failed")

	m.StatMock.ReturnValue = expectedInfo
	m.StatMock.Err = expectedErr

	info, err := m.Stat("/var/app/code")

	if !m.StatMock.Called || m.StatMock.CallCount != 1 {
		t.Fatalf("expected StatMock called once, got count=%d", m.StatMock.CallCount)
	}
	if m.StatMock.Inputs[0] != "/var/app/code" {
		t.Errorf("expected path %q, got %q", "/var/app/code", m.StatMock.Inputs[0])
	}
	if info != expectedInfo {
		t.Errorf("expected FileInfo %+v, got %+v", expectedInfo, info)
	}
	if !errors.Is(err, expectedErr) {
		t.Errorf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockDirectoryFS_Mkdir(t *testing.T) {
	m := &MockDirectoryFS{}
	expectedErr := errors.New("mkdir failed")
	m.MkdirMock.Err = expectedErr

	err := m.Mkdir("/var/app/code", 0755)

	if !m.MkdirMock.Called || m.MkdirMock.CallCount != 1 {
		t.Fatalf("expected MkdirMock called once, got count=%d", m.MkdirMock.CallCount)
	}
	expectedInput := MkdirInput{Path: "/var/app/code", Mode: 0755}
	if m.MkdirMock.Inputs[0] != expectedInput {
		t.Errorf("expected input %+v, got %+v", expectedInput, m.MkdirMock.Inputs[0])
	}
	if !errors.Is(err, expectedErr) {
		t.Errorf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockDirectoryFS_Remove(t *testing.T) {
	m := &MockDirectoryFS{}
	expectedErr := errors.New("remove failed")
	m.RemoveMock.Err = expectedErr

	err := m.Remove("/var/app/code")

	if !m.RemoveMock.Called || m.RemoveMock.CallCount != 1 {
		t.Fatalf("expected RemoveMock called once, got count=%d", m.RemoveMock.CallCount)
	}
	if m.RemoveMock.Inputs[0] != "/var/app/code" {
		t.Errorf("expected path %q, got %q", "/var/app/code", m.RemoveMock.Inputs[0])
	}
	if !errors.Is(err, expectedErr) {
		t.Errorf("expected error %v, got %v", expectedErr, err)
	}
}
