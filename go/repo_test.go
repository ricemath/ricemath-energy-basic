package energybasic

import (
	"io/fs"
	"testing"

	"ricemath.com/energy-basic/internal/repotest"
)

// repoFile reads rel, a path from the repository root; it skips when the clone is absent.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	return repotest.File(t, rel)
}

// repoDir opens the folder rel, a path from the repository root; it skips when the clone is absent.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return repotest.Dir(t, rel)
}
