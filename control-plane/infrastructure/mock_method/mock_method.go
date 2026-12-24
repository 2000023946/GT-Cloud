package mock_method

type MockMethod[Input any, Output any] struct {
	Called    bool
	CallCount int
	Inputs    []Input

	ReturnValue Output
	Err         error

	Callback func(input Input) (Output, error)
}

func (m *MockMethod[Input, Output]) Execute(input Input) (Output, error) {
	m.Called = true
	m.CallCount++
	m.Inputs = append(m.Inputs, input)

	if m.Callback != nil {
		return m.Callback(input)
	}

	return m.ReturnValue, m.Err
}
