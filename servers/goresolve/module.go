package main

import (
	"os"
	"path/filepath"
	"strings"
)

const (
	moduleFile = "go.mod"
	moduleWord = "module"
)

type module struct {
	name   string
	folder string
}

func (m module) contains(importPath string) bool {
	return m.name != "" && (importPath == m.name || strings.HasPrefix(importPath, m.name+"/"))
}

func findModule(folder string) module {
	text, err := os.ReadFile(filepath.Join(folder, moduleFile))

	if err == nil {
		return module{moduleName(string(text)), folder}
	}

	above := filepath.Dir(folder)

	if above == folder {
		return module{}
	}

	return findModule(above)
}

func moduleName(text string) string {
	for _, line := range strings.Split(text, "\n") {
		words := strings.Fields(line)

		if len(words) > 1 && words[0] == moduleWord {
			return strings.Trim(words[1], `"`)
		}
	}

	return ""
}
