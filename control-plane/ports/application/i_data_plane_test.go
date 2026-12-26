package application

import "testing"

func TestDataPlaneError_Error(t *testing.T) {
	err := &DataPlaneError{StatusCode: 400, Body: "bad job"}

	expected := "data plane request failed: HTTP 400: bad job"
	if err.Error() != expected {
		t.Errorf("expected %q, got %q", expected, err.Error())
	}
}
