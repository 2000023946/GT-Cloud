package code_repository

import (
	"os"
	"path/filepath"
	"testing"

	disk "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/disk_manager/real"
	file_mock "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/file/mock"
)

func TestSaveRejectsInvalidFilename(t *testing.T) {
	repo := New(&disk.DiskManager{}, t.TempDir())

	if _, err := repo.Save(nil); err == nil {
		t.Fatal("accepted nil file")
	}

	for _, name := range []string{"", ".", "..", "../secret", `..\secret`, "C:secret"} {
		codeFile := file_mock.CreateMockCodeFile(name, 0)

		if _, err := repo.Save(&codeFile); err == nil {
			t.Fatalf("accepted %q", name)
		}
	}
}

func TestDeleteRejectsOutsideOrNonFile(t *testing.T) {
	root := t.TempDir()
	repo := New(&disk.DiskManager{}, root)

	outside := filepath.Join(t.TempDir(), "keep")
	if err := os.WriteFile(outside, []byte("keep"), 0600); err != nil {
		t.Fatal(err)
	}

	for _, path := range []string{root, outside, filepath.Join(root, "missing")} {
		if err := repo.Delete(path); err == nil {
			t.Fatalf("accepted %q", path)
		}
	}

	dir := filepath.Join(root, "dir")
	if err := os.Mkdir(dir, 0700); err != nil {
		t.Fatal(err)
	}

	if err := repo.Delete(dir); err == nil {
		t.Fatal("accepted directory")
	}

	if _, err := os.Stat(outside); err != nil {
		t.Fatal("outside file affected", err)
	}
}
