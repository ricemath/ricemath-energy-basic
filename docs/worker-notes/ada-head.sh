set -euo pipefail
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd /home/kevin/.cache/skybuild-keeper-runs/run-154448-21fec674f1b043c69a7093a65bbee712/demand-663323c7d64b4cecbcca72eb1eb845c3-20261223-164430/work
