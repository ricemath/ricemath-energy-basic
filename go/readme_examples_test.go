package energybasic

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// readmeExample is one go block of go/README.md and the text block after it.
type readmeExample struct {
	code, want string
	program    bool
}

// readmeExamples returns each go block that a text block follows. Blocks inside a list are indented.
func readmeExamples(t *testing.T) []readmeExample {
	t.Helper()
	pattern := regexp.MustCompile("(?m)^( *)```go\n((?s:|.*?\n)) *```\n\n *```text\n((?s:|.*?\n)) *```\n")
	matches := pattern.FindAllStringSubmatch(readModuleFile(t, "README.md"), -1)
	found := make([]readmeExample, 0, len(matches))
	for _, match := range matches {
		indent := match[1]
		undent := func(block string) string {
			lines := strings.Split(strings.TrimRight(block, "\n"), "\n")
			for i := range lines {
				lines[i] = strings.TrimPrefix(lines[i], indent)
			}
			return strings.Join(lines, "\n") + "\n"
		}
		code := undent(match[2])
		found = append(found, readmeExample{code, undent(match[3]), strings.HasPrefix(code, "package main\n")})
	}
	return found
}

// runGoMain runs the source as package main in a new folder of this module and returns its output.
func runGoMain(t *testing.T, source string) string {
	t.Helper()
	dir, err := os.MkdirTemp(".", "readmecheck")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if removeErr := os.RemoveAll(dir); removeErr != nil {
			t.Error(removeErr)
		}
	})
	if err = os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	command := exec.Command("go", "run", ".")
	command.Dir = dir
	command.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOWORK=off", "GOPROXY=off", "CGO_ENABLED=0")
	output, err := command.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, output, source)
	}
	return string(output)
}

func TestReadmeExamplesRunAndMatchTheirOutput(t *testing.T) {
	examples := readmeExamples(t)
	var snippets []readmeExample
	programs := 0
	for _, example := range examples {
		if example.program {
			programs++
			if got := runGoMain(t, example.code); got != example.want {
				t.Errorf("program output differs:\ngot  %q\nwant %q", got, example.want)
			}
		} else {
			snippets = append(snippets, example)
		}
	}
	if programs != 2 || len(snippets) < 32 {
		t.Fatalf("found %d programs and %d examples; want 2 and at least 32", programs, len(snippets))
	}
	// All snippets run in one program. Each prints a marker line first.
	var source strings.Builder
	source.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tenergybasic \"ricemath.com/energy-basic\"\n)\n\n")
	for i, snippet := range snippets {
		source.WriteString("func example" + strconv.Itoa(i) + "() {\n" + snippet.code + "}\n\n")
	}
	source.WriteString("func main() {\n")
	for i := range snippets {
		source.WriteString("\tfmt.Println(\"@@" + strconv.Itoa(i) + "\")\n\texample" + strconv.Itoa(i) + "()\n")
	}
	source.WriteString("}\n")
	got := runGoMain(t, source.String())
	for i, snippet := range snippets {
		start := "@@" + strconv.Itoa(i) + "\n"
		_, after, _ := strings.Cut(got, start)
		part, _, _ := strings.Cut(after, "@@")
		if part != snippet.want {
			t.Errorf("example %d output differs:\ngot  %q\nwant %q\n%s", i, part, snippet.want, snippet.code)
		}
	}
}
