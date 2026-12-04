This attempt fixes the two wrapper metadata findings reported by the author post-check.
I will preserve callable signatures, documentation, arithmetic, and the prior lint cleanup.
I will inspect the wrapper and its tests, make a narrow change, and run focused checks plus tools/gate.sh.
CodeGraph found no matching Python symbols; direct inspection showed both findings are public inspection metadata.
I reproduced the Vulture findings and extended the existing signature test to verify both metadata attributes in both precisions.
Focused tests exposed package initialization appending the native C symbol to each public docstring; the metadata assertion must include that existing suffix.
Ruff strict checks and lint baseline validation pass. The full gate is running.
