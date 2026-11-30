package json_adapter

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
)

type UnmarshalInput struct {
	Data   []byte
	Target any
}

type MockJsonAdapter struct {
	MarshalMethod mock_method.MockMethod[any, []byte]

	UnmarshalMethod mock_method.MockMethod[UnmarshalInput, struct{}]

	Resource resource.Resource
	Services []service.Service
}

func (m *MockJsonAdapter) Marshal(content any) ([]byte, error) {
	return m.MarshalMethod.Execute(content)
}

func (m *MockJsonAdapter) Unmarshal(data []byte, v any) error {
	input := UnmarshalInput{
		Data:   data,
		Target: v,
	}

	_, err := m.UnmarshalMethod.Execute(input)
	if err != nil {
		return err
	}

	switch result := v.(type) {
	case *resource.Resource:
		*result = m.Resource

	case *[]service.Service:
		*result = m.Services
	}

	return nil
}
