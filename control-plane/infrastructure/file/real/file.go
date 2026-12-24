package file

import (
	"mime/multipart"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

// Compile-time check ensuring File implements application.IFile
var _ application.IFile = (*File)(nil)

type File struct {
	File *multipart.FileHeader
}

func (s *File) Filename() string {
	return s.File.Filename
}

func (s *File) Open() (multipart.File, error) {
	return s.File.Open()
}

func (s *File) Size() int {
	return int(s.File.Size)
}
