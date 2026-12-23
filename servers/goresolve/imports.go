package main

import (
	"go/token"
	"go/types"
	"path"
	"path/filepath"
	"strings"
)

type moduleImporter struct {
	fset   *token.FileSet
	module module
	seen   map[string]*types.Package
}

func newModuleImporter(fset *token.FileSet, folder string) moduleImporter {
	return moduleImporter{fset, findModule(folder), map[string]*types.Package{}}
}

func (importer moduleImporter) Import(name string) (*types.Package, error) {
	if importer.seen[name] == nil {
		importer.seen[name] = emptyPackage(name)

		if read := importer.readFromModule(name); read != nil {
			importer.seen[name] = read
		}
	}

	return importer.seen[name], nil
}

func (importer moduleImporter) readFromModule(name string) *types.Package {
	if !importer.module.contains(name) {
		return nil
	}

	folder := filepath.Join(importer.module.folder, strings.TrimPrefix(name, importer.module.name))
	files := parsePackage(importer.fset, folder)

	if len(files) == 0 {
		return nil
	}

	config := types.Config{
		Importer:         importer,
		FakeImportC:      true,
		IgnoreFuncBodies: true,
		Error:            ignoreError,
	}
	read, _ := config.Check(name, importer.fset, files, nil)

	if read != nil {
		read.MarkComplete()
	}

	return read
}

func emptyPackage(name string) *types.Package {
	empty := types.NewPackage(name, packageName(name))
	empty.MarkComplete()

	return empty
}

func packageName(importPath string) string {
	last := path.Base(importPath)

	if isMajorVersion(last) {
		return path.Base(path.Dir(importPath))
	}

	return last
}

func isMajorVersion(name string) bool {
	return len(name) > 1 && name[0] == 'v' && strings.Trim(name[1:], "0123456789") == ""
}
