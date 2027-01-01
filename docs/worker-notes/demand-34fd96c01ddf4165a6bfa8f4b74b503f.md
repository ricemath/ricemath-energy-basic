Plan: replace SKIPPED lines in kotlin/php/swift/vb gate.sh with MISSING TOOL exit-1 checks; add tools/gate.d/64-language-gate-tools.sh that runs each script with a minimal PATH; fix any test expecting old text; add CHANGELOG.d entry; run focused checks only (not tools/gate.sh).
- step 64 passes alone; excel failure looks like 30s spawn timeout (status null). timing cargo run now
- raised excel replay spawn timeout 30s->180s; changelog added; committing
- last: committed; focused checks done; about 5 min left
