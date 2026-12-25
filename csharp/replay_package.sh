#!/usr/bin/env bash
# Build the C# replay against the package in a local folder and run it.
# Usage: csharp/replay_package.sh <package-folder> <work-folder>
# Only that folder is a package source. No library variable is set. The replay finds the C
# library in runtimes/<rid>/native/ of the package.
set -euo pipefail
cd "$(dirname "$0")/.."
packages=$(cd "$1" && pwd)
mkdir -p "$2"
work=$(cd "$2" && pwd)
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
test -f "$packages/RiceMath.EnergyBasic.$version.nupkg"
art="$work/artifacts"
props=(-p:UsePackage=true "-p:ArtifactsPath=$art" "-p:RestorePackagesPath=$work/packages")
dotnet restore csharp/tests/EnergyBasic.Tests.csproj --nologo -v q --source "$packages" "${props[@]}"
dotnet build csharp/tests/EnergyBasic.Tests.csproj --nologo -v q --no-restore "${props[@]}"
test -f "$work/reference.tsv" || cargo run --locked --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > "$work/reference.tsv"
unset RICEMATH_ENERGY_BASIC_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH
dotnet "$art/bin/EnergyBasic.Tests/debug/EnergyBasic.Tests.dll" "$work/reference.tsv" capi/include/ricemath_energybasic.h csharp/README.md tests/data/uncertain_reference.tsv
