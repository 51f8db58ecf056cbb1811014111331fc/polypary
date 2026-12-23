package main

import (
	"bufio"
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"io"
	"path/filepath"
)

func printDefinitions(path string, to io.Writer) error {
	fset := token.NewFileSet()
	file, err := parseFile(fset, path)

	if file == nil {
		return err
	}

	files := append([]*ast.File{file}, parseSiblings(fset, path, file.Name.Name)...)
	uses := map[*ast.Ident]types.Object{}
	config := types.Config{
		Importer:    newModuleImporter(fset, filepath.Dir(path)),
		FakeImportC: true,
		Error:       ignoreError,
	}
	config.Check(file.Name.Name, fset, files, &types.Info{Uses: uses})

	out := bufio.NewWriter(to)

	ast.Inspect(file, func(node ast.Node) bool {
		name, isName := node.(*ast.Ident)

		if isName && uses[name] != nil {
			fmt.Fprintln(out, describe(fset, path, name, uses[name]))
		}

		return true
	})

	return out.Flush()
}

func describe(fset *token.FileSet, path string, name *ast.Ident, object types.Object) string {
	definition := fset.Position(object.Pos())
	otherFile := definition.Filename

	if otherFile == path {
		otherFile = ""
	}

	return fmt.Sprintf("%d %d %s", fset.Position(name.Pos()).Offset, definition.Line-1, otherFile)
}

func ignoreError(error) {}
