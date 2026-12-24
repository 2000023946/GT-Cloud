package app

import "github.com/google/uuid"

type App struct {
	ID       string `json:"id"`
	CodePath string `json:"code_path"`
	Command  string `json:"command"`
}

func CreateApp(codepath string, command string) *App {
	return &App{
		ID:       uuid.New().String(),
		CodePath: codepath,
		Command:  command,
	}
}
