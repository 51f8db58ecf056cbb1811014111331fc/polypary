package main

import (
	"go/ast"
	"go/parser"
	"go/token"
	"path/filepath"
	"strings"
)

const testSuffix = "_test.go"

func parseFile(fset *token.FileSet, path string) (*ast.File, error) {
	return parser.ParseFile(fset, path, nil, parser.SkipObjectResolution)
}

func parseSiblings(fset *token.FileSet, path, packageName string) []*ast.File {
	var siblings []*ast.File

	for _, other := range goFiles(filepath.Dir(path)) {
		if filepath.Base(other) == filepath.Base(path) {
			continue
		}

		if file, _ := parseFile(fset, other); file != nil && file.Name.Name == packageName {
			siblings = append(siblings, file)
		}
	}

	return siblings
}

func parsePackage(fset *token.FileSet, folder string) []*ast.File {
	var files []*ast.File

	for _, path := range goFiles(folder) {
		if strings.HasSuffix(path, testSuffix) {
			continue
		}

		file, _ := parseFile(fset, path)

		if file != nil && (len(files) == 0 || file.Name.Name == files[0].Name.Name) {
			files = append(files, file)
		}
	}

	return files
}

func goFiles(folder string) []string {
	paths, _ := filepath.Glob(filepath.Join(folder, "*.go"))

	return paths
}
