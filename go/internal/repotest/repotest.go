// Package repotest finds files of the repository that holds the go/ folder.
package repotest

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

func root(t testing.TB) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found")
		}
		dir = parent
	}
}

func missing(t testing.TB, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found in the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// File returns the file rel, a path from the repository root.
func File(t testing.TB, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(root(t), filepath.FromSlash(rel)))
	if err != nil {
		missing(t, rel)
	}
	return data
}

// Dir returns the folder rel, a path from the repository root.
func Dir(t testing.TB, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(root(t), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		missing(t, rel)
	}
	return os.DirFS(path)
}
