package clean

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

type CleanUseCase struct {
	DataPlane    application.IDataPlane
	CodeStore    repository.ICodeRepository
	ServiceStore repository.IServiceRepository
}

func (s *CleanUseCase) Execute() error {
	s.CodeStore.DeleteAllCodeFiles()
	s.ServiceStore.DeleteAll()
	s.DataPlane.DeleteAllJobs()
	return nil
}
