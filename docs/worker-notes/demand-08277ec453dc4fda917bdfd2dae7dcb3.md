# Worker notes: ENERGY-GATE-SHOWS-THE-GNATCHECK-FINDINGS

- Plan: in tools/gate.sh, the "Ada: gnatcheck" step deletes the old gnatcheck.out, runs gnatcheck -q, and on failure prints each line of gnatcheck.out that names file:line:col. If the file is missing or has no such line, print gnatcheck output and the path searched.
- Copy the repair pattern already used by the aerobasic and conv libraries.
- Update the checksum file that names tools/gate.sh and add one line to CHANGELOG.md.
- Prove with a temporary broken function, then remove it. Do not commit that function.
- Run only the gnatcheck step checks, not the whole gate.
