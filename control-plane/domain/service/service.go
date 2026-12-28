package service

import (
	"github.com/google/uuid"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
)

type Service struct {
	ID              string            `json:"id"`
	Name            string            `json:"name"`
	App             app.App           `json:"app"`
	SystemID        string            `json:"system_id"`
	DesiredReplicas int               `json:"desired_replicas"`
	Resources       resource.Resource `json:"resources"`
}

func CreateService(newApp app.App, resources resource.Resource, name string) Service {
	return Service{
		ID:              uuid.New().String(),
		Name:            name,
		App:             newApp,
		SystemID:        uuid.New().String(),
		DesiredReplicas: 1,
		Resources:       resources,
	}
}
