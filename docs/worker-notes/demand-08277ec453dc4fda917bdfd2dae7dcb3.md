# Worker notes: ENERGY-GATE-SHOWS-THE-GNATCHECK-FINDINGS

- Plan: in tools/gate.sh, the "Ada: gnatcheck" step deletes the old gnatcheck.out, runs gnatcheck -q, and on failure prints each line of gnatcheck.out that names file:line:col. If the file is missing or has no such line, print gnatcheck output and the path searched.
- Copy the repair pattern already used by the aerobasic and conv libraries.
- Update the checksum file that names tools/gate.sh and add one line to CHANGELOG.md.
- Prove with a temporary broken function, then remove it. Do not commit that function.
- Run only the gnatcheck step checks, not the whole gate.
- Found: the repair (findings print, old file removed) and the CHANGELOG line were already on the branch. No checksum file in the repo names gate.sh.
- Found a defect: the log redirect failed when the object folder was absent. Added mkdir -p of the lib folder before the rm. Tested with a shell-function stub (gnatcheck is not installed here): finding prints file:line:col, silent prints the fallback, clean after a finding prints no stale line.
- Not done: the real gnatcheck proof with a broken function, because the tool is absent here.
- Last line: committing tools/gate.sh and this note.
