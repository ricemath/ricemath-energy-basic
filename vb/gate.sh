#!/usr/bin/env bash
# Visual Basic gate: builds the example and the tests over the C# assembly, runs them, checks the page.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."

mkdir -p target/vb
rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
NOSRC="$PWD/target/vb/nosrc"
LIB="$PWD/target/release/libricemath_energy_basic_capi.so"

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-energy-basic-capi
test -s "$LIB"

echo "Visual Basic: replay data (same command as the C# step)"
cargo run --offline --locked --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/vb/reference.tsv
test -s target/vb/reference.tsv

echo "Visual Basic: restore with no package source and build with warnings as errors"
for project in vb/example/Example.vbproj vb/tests/RiceMath.EnergyBasic.Vb.Tests.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$NOSRC" --nologo -v q
  dotnet build "$project" -c Release -warnaserror --no-restore --nologo -v q
done

echo "Visual Basic: tests"
RICEMATH_ENERGY_BASIC_LIB="$LIB" dotnet target/vb/bin/RiceMath.EnergyBasic.Vb.Tests/release/RiceMath.EnergyBasic.Vb.Tests.dll \
  target/vb/reference.tsv tests/data/uncertain_reference.tsv vb/README.md

echo "Visual Basic: the example of the page"
python3 -I - <<'PYPAGE'
import os, re, subprocess, sys
from pathlib import Path
page = Path("vb/README.md").read_text(encoding="utf-8")
m = re.search(r"## Complete example.*?```vb\n(.*?)```.*?Output:\n\n```text\n(.*?)```", page, re.S)
if not m:
    sys.exit("the page has no complete example with its output")
code, want = m.group(1), m.group(2)
if code.strip() != Path("vb/example/Program.vb").read_text(encoding="utf-8").strip():
    sys.exit("the example of the page differs from vb/example/Program.vb")
env = dict(os.environ, RICEMATH_ENERGY_BASIC_LIB=str(Path("target/release/libricemath_energy_basic_capi.so").resolve()))
got = subprocess.run(["dotnet", "target/vb/bin/Example/release/Example.dll"], env=env, check=True, capture_output=True, text=True).stdout
if got.strip() != want.strip():
    sys.exit(f"example output differs: got {got!r} want {want!r}")
print("page example ok")
PYPAGE
echo "Visual Basic: ok"
