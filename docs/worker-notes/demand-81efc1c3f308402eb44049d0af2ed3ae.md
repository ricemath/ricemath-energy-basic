Plan: the task work (include list, gate step, tests, release.yml, checklist) is already on the branch.
The review failed only because golangci-lint refused to start while another golangci-lint ran on the box (exit 3).
I will make the gate golangci-lint call wait for a parallel runner (--allow-serial-runners), then run tools/gate.sh to GATE GREEN.
