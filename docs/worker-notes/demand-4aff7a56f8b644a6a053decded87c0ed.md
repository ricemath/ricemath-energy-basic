Plan: change macos-13->macos-15-intel and macos-14->macos-15 in wheels.yml; add gate check that fails on macos-13/14 in .github/workflows; run tools/gate.sh.
Edited wheels.yml runners, added tools/check_runners.py and gate.sh step. Next: run gate.
