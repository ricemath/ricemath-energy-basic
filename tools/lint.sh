#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
PATH="$JS/.bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin"
export PATH LC_ALL=C.UTF-8
for tool in git mktemp sort cut grep cat touch rm; do
    command -v "$tool" >/dev/null 2>&1 || { echo "lint: required tool $tool is missing" >&2; exit 1; }
done
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-fixed
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
    C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    # TypeScript checking applies when the project configuration exists.
    if [ -f tools/lint/tsconfig.lint.json ]; then tsc -p tools/lint/tsconfig.lint.json; fi
}

lint_go() {
    gofmt_out=$(gofmt -l go) || return 1
    test -z "$gofmt_out" || { printf '%s\n' "$gofmt_out"; return 1; }
    (cd go && go vet ./...) || return 1
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

}

lint_ada() {
    export RICEMATH_ADA_OBJ="$OUT/ada"
    mkdir -p "$RICEMATH_ADA_OBJ/lib" "$RICEMATH_ADA_OBJ/libdir"
    gnatformat --check -P ada/ricemath_energy_basic.gpr || return 1
    gnatcheck -P ada/ricemath_energy_basic.gpr -rules -from="$PWD/ada/gnatcheck.rules"
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    javac --release 22 -parameters -Xlint:all -Werror -d "$OUT/java" java/src/main/java/com/ricemath/energybasic/*.java java/src/test/java/com/ricemath/energybasic/*.java || return 1
    javadoc --release 22 -quiet -Xdoclint:all -Werror -d "$OUT/java-doc" java/src/main/java/com/ricemath/energybasic/*.java
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() {
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostic" || wait="$wait $f"
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostic" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

perl_files() { files perl '*.pm' '*.t' '*.pl' 'Makefile.PL'; }

lint_perl() {
for f in $(perl_files | grep '\.pm$'); do
  # podchecker exits 2 when a file has no POD at all; such a file has nothing to check.
  if grep -qE '^=[a-zA-Z]' "$f"; then
    podchecker -warnings -warnings "$f"
  else
    echo "$f does not contain any pod commands."
  fi
done

perlcritic --profile perl/.perlcriticrc $(perl_files)
bad_critic=$(grep -nE '## *no critic' $(perl_files) | grep -vE '## *no critic *\([A-Za-z]+::[A-Za-z:]+\) -- .+' || true)
if [ -n "$bad_critic" ]; then
  echo "$bad_critic"
  echo "FAIL: a '## no critic' line needs a named policy and ' -- ' reason"
  exit 1
fi

for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

}

lint_matlab() {
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" --brief matlab/; fi
done
if grep -rnE 'mh:ignore_style|pragma Justify' matlab/ --include='*.m' | grep -vE 'mh:ignore_style -- .+|pragma Justify\(mh_metric, "[^"]+", "[^" ]([^"]*)"\);'; then
  echo "FAIL: MATLAB lint exceptions need a reason"; exit 1
fi

MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
OCTAVE_INC=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$OCTAVE_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$OCTAVE_INC"
printf '%s\n' "$OCTAVE_INC/mex.h" > "$OUT/mex-includes"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --includes-file="$OUT/mex-includes" matlab/src/mex_core.c

}

lint_excel() {
    JS_TOOLS=${JS%/node_modules}
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

# Check lint exception reasons.
python3 -I - <<'PYEXCEL'
import pathlib
import re
import sys
valid = re.compile(r"// eslint-disable-next-line [@\w/.-]+(?:,\s*[@\w/.-]+)* -- \S.*$")
bad = False
for path in sorted(pathlib.Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not valid.fullmatch(line.strip()):
            print(f"{path}:{number}: lint exception needs a named rule and ' -- ' reason")
            bad = True
sys.exit(1 if bad else 0)
PYEXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

}

lint_xll() {
    XLL_CC=x86_64-w64-mingw32-gcc
XLL_INCLUDE=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
}

lint_kotlin() {
    javac --release 22 -parameters -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/energybasic/*.java || return 1
    kotlinc -Werror -jvm-target 22 -java-parameters -cp "$OUT/kotlin-java" -d "$OUT/kotlin" kotlin/src/main/kotlin/com/ricemath/energybasic/kotlin/*.kt kotlin/src/test/kotlin/TestMain.kt
}

lint_php() {
find php -name '*.php' | sort | while read -r file; do php -l "$file" >/dev/null || exit 1; done

}

lint_swift() {
    for f in $(files swift '*.swift'); do swiftc -frontend -parse "$f" || return 1; done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    function=$language
    [ "$language" != excel-xll ] || function=xll
    (set -e; lint_"$function") >"$OUT/$language.txt" 2>&1
    result=$?
    if [ "$result" -ne 0 ]; then cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; fi
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
