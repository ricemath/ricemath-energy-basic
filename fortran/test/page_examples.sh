#!/usr/bin/env bash
# Builds each program of fortran/README.md that a text block follows, runs it, and compares its output.
# Run from the repository root: page_examples.sh <folder of the built module> <C library>
set -euo pipefail
out=${1:-target/fortran}
lib=${2:-target/release/libricemath_energy_basic_capi.a}
mkdir -p "$out/page"
python3 -I - "$out/page" <<'PY'
import re, sys
text = open("fortran/README.md", encoding="utf-8").read()
pairs = re.findall(r"```fortran\n(program (?:(?!```).)*?)```\n\n```text\n(.*?)```\n", text, re.S)
if len(pairs) < 5:
    sys.exit("fortran/README.md has fewer than 5 examples with output")
for i, (code, want) in enumerate(pairs):
    open(f"{sys.argv[1]}/p{i}.f90", "w", encoding="utf-8").write(code)
    open(f"{sys.argv[1]}/p{i}.want", "w", encoding="utf-8").write(want)
PY
flags=(-std=f2018 -Wall -Wextra -Werror -fcheck=all -J "$out" -I "$out")
for src in "$out"/page/p*.f90; do
  base=${src%.f90}
  gfortran "${flags[@]}" "$src" "$out/ricemath_energybasic.o" "$lib" -ldl -lpthread -lm -o "$base"
  "$base" > "$base.got"
  cmp "$base.got" "$base.want" || { echo "page example differs: $src"; exit 1; }
done
echo "fortran page examples ok"
