package energybasic

import (
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"strconv"
	"strings"
	"testing"
)

func readGoDocFile(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func parseGoDocFile(t *testing.T, path, source string) *ast.File {
	t.Helper()
	file, err := parser.ParseFile(token.NewFileSet(), path, source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	return file
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	document := readGoDocFile(t, "docs/go.md")
	source := readGoDocFile(t, "go/example_test.go")
	parts := strings.Split(source, "// docs:start\n")
	if len(parts) != 3 {
		t.Fatal("expected two marked examples")
	}
	for _, part := range parts[1:] {
		code, _, ok := strings.Cut(part, "// docs:end")
		if !ok {
			t.Fatal("missing docs:end")
		}
		lines := strings.Split(strings.TrimSpace(code), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		block := "```go\n" + strings.Join(lines, "\n") + "\n```"
		if !strings.Contains(document, block) {
			t.Errorf("docs/go.md missing Go block:\n%s", block)
		}
	}
	var output strings.Builder
	for _, example := range doc.Examples(parseGoDocFile(t, "example_test.go", source)) {
		if example.Name == "BalancePoint" || example.Name == "_errors" {
			output.WriteString(example.Output)
		}
	}
	_, after, ok := strings.Cut(document, "<!-- expected output of go/example_test.go -->\n```text\n")
	if !ok {
		t.Fatal("docs/go.md missing expected output block")
	}
	actual, _, closed := strings.Cut(after, "```")
	if !closed || output.Len() == 0 {
		t.Fatal("missing output or closing fence")
	}
	want := output.String()
	if actual != want {
		gotLines, wantLines := strings.Split(actual, "\n"), strings.Split(want, "\n")
		for i := range max(len(gotLines), len(wantLines)) {
			if i >= len(gotLines) || i >= len(wantLines) || gotLines[i] != wantLines[i] {
				t.Fatalf("docs/go.md output line %d differs: got %q; want %q", i+1, actual, want)
			}
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := readGoDocFile(t, "docs/go.md")
	source := readGoDocFile(t, "go/series_test.go")
	file := parseGoDocFile(t, "series_test.go", source)
	count := 0
	ast.Inspect(file, func(node ast.Node) bool {
		fn, ok := node.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			return true
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			index, ok := pair.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := index.X.(*ast.Ident)
			key, keyOK := pair.Key.(*ast.BasicLit)
			if !ok || !keyOK {
				return true
			}
			rust, err := strconv.Unquote(key.Value)
			if err != nil {
				t.Fatal(err)
			}
			count++
			for _, entry := range []string{rust, name.Name} {
				if !strings.Contains(document, "`"+entry+"`") {
					t.Errorf("docs/go.md missing API name %s", entry)
				}
			}
			return false
		})
		return false
	})
	if count != 60 {
		t.Fatalf("expected 60 mapped functions, found %d", count)
	}
}
