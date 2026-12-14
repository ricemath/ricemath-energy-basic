Resolve the merge conflict in excel/tests/docs.test.ts while preserving both branches' documentation checks.
Read the repository plan and relevant test inputs before choosing the combined assertions.
Run the focused documentation tests, then tools/gate.sh and investigate any failure within scope.
Leave resolved files on disk for the launcher; do not write Git metadata.
The supplied tree already contains the merged documentation test and has no unmerged index entries; checking its behavior and reproducing the reported gate timeout before making changes.
All six focused docs tests passed. Strengthened the merged README test to retain the base branch's grouping intent: both absolute guide links must share the build bullet, as well as each occurring once. The full gate is running.
The strengthened six-test suite passed in under half a second. Prettier requested wrapping of the new predicate; applied its formatter while the gate continues through the Rust checks.
