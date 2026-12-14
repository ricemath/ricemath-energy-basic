package energybasic

import (
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

func readGoDocFile(t *testing.T, path string) string {
	t.Helper()
	data := repoFile(t, path)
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

func readModuleFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeHasTheSectionsInOrder(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	headings := []string{
		"# energybasic, for Go\n",
		"[![Go Reference](https://pkg.go.dev/badge/ricemath.com/energy-basic.svg)](https://pkg.go.dev/ricemath.com/energy-basic)",
		"\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n",
		"\n## Number types\n", "\n## Accuracy\n", "\n## Release notes\n", "\n## Help\n",
		"\n## Technical notes\n", "<!-- user-page -->",
	}
	position := 0
	for _, heading := range headings {
		index := strings.Index(readme[position:], heading)
		if index < 0 {
			t.Fatalf("README.md misses %q after byte %d", heading, position)
		}
		position += index + len(heading)
	}
}

// firstMarkedExample returns the dedented code of the first docs:start part and the output of its example.
func firstMarkedExample(t *testing.T) (code, output string) {
	t.Helper()
	source := readModuleFile(t, "example_test.go")
	_, after, ok := strings.Cut(source, "// docs:start\n")
	if !ok {
		t.Fatal("example_test.go has no docs:start")
	}
	body, _, ok := strings.Cut(after, "// docs:end")
	if !ok {
		t.Fatal("missing docs:end")
	}
	lines := strings.Split(strings.TrimSpace(body), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	for _, example := range doc.Examples(parseGoDocFile(t, "example_test.go", source)) {
		if example.Name == "BalancePoint" {
			return strings.Join(lines, "\n"), example.Output
		}
	}
	t.Fatal("example BalancePoint not found")
	return "", ""
}

func fencedBlock(t *testing.T, document, lang string) string {
	t.Helper()
	_, after, ok := strings.Cut(document, "```"+lang+"\n")
	if !ok {
		t.Fatalf("README.md has no %s block", lang)
	}
	block, _, ok := strings.Cut(after, "```")
	if !ok {
		t.Fatalf("README.md %s block is not closed", lang)
	}
	return block
}

// firstDifference names the first line that differs, or returns an empty string.
func firstDifference(got, want string) string {
	gotLines, wantLines := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i := range max(len(gotLines), len(wantLines)) {
		if i >= len(gotLines) || i >= len(wantLines) || gotLines[i] != wantLines[i] {
			return "line " + strconv.Itoa(i+1) + " differs"
		}
	}
	return ""
}

func TestReadmeExampleMatchesTheTestExample(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	code, output := firstMarkedExample(t)
	program := fencedBlock(t, readme, "go")
	if !strings.HasPrefix(program, "package main\n") {
		t.Fatal("README.md program does not start with package main")
	}
	_, body, ok := strings.Cut(program, "func main() {\n")
	if !ok {
		t.Fatal("README.md program has no func main")
	}
	lines := strings.Split(strings.TrimSuffix(strings.TrimSpace(body), "}"), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	if diff := firstDifference(strings.TrimSpace(strings.Join(lines, "\n")), code); diff != "" {
		t.Fatalf("README.md go block: %s", diff)
	}
	if diff := firstDifference(fencedBlock(t, readme, "text"), output); diff != "" {
		t.Fatalf("README.md output block: %s", diff)
	}
}

func TestFirstDifferenceNamesTheLine(t *testing.T) {
	if got := firstDifference("a\nb\n", "a\nc\n"); got != "line 2 differs" {
		t.Fatalf("got %q", got)
	}
	if got := firstDifference("a\n", "a\n"); got != "" {
		t.Fatalf("got %q", got)
	}
}

// headingAnchors returns the anchors that GitHub makes from the headings of a document.
func headingAnchors(document string) map[string]bool {
	anchors := map[string]bool{}
	for _, match := range regexp.MustCompile(`(?m)^#{1,6} (.+)$`).FindAllStringSubmatch(document, -1) {
		slug := regexp.MustCompile(`[^a-z0-9 _-]`).ReplaceAllString(strings.ToLower(match[1]), "")
		anchors[strings.ReplaceAll(slug, " ", "-")] = true
	}
	return anchors
}

func TestGoDocumentLinksResolve(t *testing.T) {
	links := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range links.FindAllStringSubmatch(readModuleFile(t, name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if anchor, ok := strings.CutPrefix(target, "#"); ok {
				if !headingAnchors(readModuleFile(t, name))[anchor] {
					t.Errorf("%s: no heading for link %q", name, target)
				}
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(strings.SplitN(target, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersionIsVersion(t *testing.T) {
	changelog := readModuleFile(t, "CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if len(top) < 2 || top[1] != Version {
		t.Fatalf("CHANGELOG.md top version %v; want %s", top, Version)
	}
	if !strings.Contains(changelog, "`go/v<version>`") {
		t.Fatal("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

func TestNoFileNamesTheOldReplaceText(t *testing.T) {
	banned := []string{
		"replace " + "ricemath.com/energy-basic",
		"github.com/ricemath/ricemath-energy-basic" + "-rust/go",
	}
	err := fs.WalkDir(os.DirFS("."), ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || path == "docs_test.go" {
			return err
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		for _, text := range banned {
			if strings.Contains(string(data), text) {
				t.Errorf("%s names %q", path, text)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
