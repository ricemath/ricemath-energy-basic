#!/usr/bin/env bash
# Builds the module, the test and the example with gfortran and runs them.
# Run from the repository root, after: cargo build --release -p ricemath-energy-basic-capi
set -euo pipefail
out=${1:-target/fortran}
mkdir -p "$out"
lib=target/release/libricemath_energy_basic_capi.a
flags=(-std=f2018 -Wall -Wextra -Werror -fcheck=all -J "$out" -I "$out")
gfortran "${flags[@]}" -c fortran/src/ricemath_energybasic.f90 -o "$out/ricemath_energybasic.o"
gfortran "${flags[@]}" -c fortran/src/ricemath_energybasic_uncertain.f90 -o "$out/ricemath_energybasic_uncertain.o"
gfortran "${flags[@]}" -c fortran/test/uncertain_dispatch.f90 -o "$out/uncertain_dispatch.o"
gfortran "${flags[@]}" fortran/test/uncertain.f90 "$out/uncertain_dispatch.o" "$out/ricemath_energybasic_uncertain.o" "$out/ricemath_energybasic.o" "$lib" -ldl -lpthread -lm -o "$out/uncertain"
gfortran "${flags[@]}" fortran/test/check.f90 "$out/ricemath_energybasic.o" "$lib" -ldl -lpthread -lm -o "$out/check"
gfortran "${flags[@]}" fortran/example/example.f90 "$out/ricemath_energybasic.o" "$lib" -ldl -lpthread -lm -o "$out/example"
gfortran "${flags[@]}" fortran/test/heating.f90 "$out/ricemath_energybasic.o" "$lib" -ldl -lpthread -lm -o "$out/heating"
"$out/heating"
"$out/check" tests/fixtures/values.tsv
"$out/uncertain" tests/data/uncertain_reference.tsv
bash fortran/test/page_examples.sh "$out" "$lib"
