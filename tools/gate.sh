#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export RICEMATH_JS_TOOLS="$JS_TOOLS"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
# The repository toolchain file selects the compiler. An inherited toolchain name must not replace it.
unset RUSTUP_TOOLCHAIN
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) return ;;
  esac
  # The active compiler may not list a target that this machine can install without a new tool.
  rustup target add "$1" >/dev/null 2>&1 || true
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

QEMU_AARCH64=qemu-aarch64
if ! command -v "$QEMU_AARCH64" >/dev/null 2>&1; then
  QEMU_AARCH64=qemu-aarch64-static
fi
for tool in c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove R Rscript \
  python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier "$QEMU_AARCH64" aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required Office.js package $package is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "third-party licence notices are current"
python3 -I tools/third_party_notices.py --check
python3 -I tools/check_notice_copies.py

step "shared number crate: vendor copy matches SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JSWORKFLOWS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
const pinned = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S.*$/;
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${name}`, 'utf8').split(/\r?\n/);
    lines.forEach((line, index) => {
      if (/^\s*(?:-\s*)?uses:/.test(line) && !pinned.test(line)) {
        console.error(`gate: ERROR: ${folder}/${name}:${index + 1}: action must use a full commit hash and # TAG`);
        process.exitCode = 1;
      }
    });
  }
}
JSWORKFLOWS

step "wheels workflow: py-v tag trigger, pinned publish job, id-token only in publish"
python3 -I - <<'PYWHEELS'
import pathlib
import re
import sys

name = ".github/workflows/wheels.yml"
text = pathlib.Path(name).read_text(encoding="utf-8")


def fail(message):
    sys.exit("gate: ERROR: " + name + ": " + message)


if not re.search(r"^on:\n  push:\n    tags: \[['\"]py-v\*['\"]\]\n  workflow_dispatch:\n", text, re.M):
    fail("trigger must be push tags py-v* and workflow_dispatch only")
if re.search(r"'v\*'|\"v\*\"", text):
    fail("a v* tag trigger must not start the wheels workflow")
starts = [(m.group(1), m.start()) for m in re.finditer(r"^  ([A-Za-z_][\w-]*):\n", text, re.M)]
names = [job for job, _ in starts]
if "publish" not in names:
    fail("missing job publish")
body = dict()
for index, (job, start) in enumerate(starts):
    end = starts[index + 1][1] if index + 1 < len(starts) else len(text)
    body[job] = text[start:end]
publish = body["publish"]
if not re.search(r"^    needs: wheels$", publish, re.M):
    fail("publish must need the build job wheels")
if not re.search(r"^    environment:\n      name: pypi\n      url: https://pypi\.org/p/pyrmathenergybasic$", publish, re.M):
    fail("publish must use environment pypi with url https://pypi.org/p/pyrmathenergybasic")
if not re.search(r"if: startsWith\(github\.ref, 'refs/tags/py-v'\)", publish):
    fail("publish must run only when github.ref starts with refs/tags/py-v")
if "pypa/gh-action-pypi-publish@" not in publish:
    fail("publish must use pypa/gh-action-pypi-publish")
if "packages-dir: dist" not in publish or "pattern: wheels-*" not in publish:
    fail("publish must download wheels-* artifacts and publish from dist")
if "python/pyproject.toml" not in publish or "GITHUB_REF_NAME" not in publish:
    fail("publish must check the version against the tag")
if "pyrmathenergybasic-" not in publish:
    fail("publish must check the dist file names")
for job in names:
    if "id-token: write" in body[job] and job != "publish":
        fail("only publish may carry id-token: write (found in " + job + ")")
if text.count("id-token: write") != 1:
    fail("id-token: write must appear exactly once, in publish")
if not re.search(r"quay\.io/pypa/manylinux\w+_x86_64", text) or "quay.io/pypa/musllinux" not in text:
    fail("the build job must build in the manylinux and musllinux images: PyPI refuses linux_* tags")
if "PyO3/maturin-action" in text:
    fail("the template builds with the maturin module, not maturin-action")
PYWHEELS

step "workflows name no retired macOS runner (macos-13, macos-14)"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py .github/workflows

step "npm workflow: publish only on a tag, dry run otherwise"
python3 -I tools/check_python_version.py --self-test
python3 -I tools/check_python_version.py
python3 tools/check_npm_workflow.py --self-test
python3 tools/check_npm_workflow.py .github/workflows/npm.yml

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
import pathlib
import re
import sys

try:
    citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))

    def fields(name, *, top=False):
        # These seed fields are scalar YAML values; no YAML dependency is needed.
        prefix = "^" if top else r"^\s*(?:-\s*)?"
        return re.findall(prefix + re.escape(name) + r":[ \t]*(.*)$", citation, re.M)

    def scalar(value):
        value = value.strip()
        if value.startswith('"'):
            return json.loads(value)
        if value.startswith("'") and value.endswith("'"):
            return value[1:-1].replace("''", "'")
        return value

    def require(condition, message):
        if not condition:
            raise ValueError(message)

    require(fields("cff-version", top=True) == ["1.2.0"], "cff-version must be 1.2.0")
    titles = fields("title", top=True)
    require(len(titles) == 1 and bool(scalar(titles[0])), "CITATION.cff needs a title")
    require(fields("license", top=True) == ['"MIT OR Apache-2.0"'], "CITATION.cff license mismatch")
    for field in ("orcid", "doi", "date-released"):
        require(all(value.strip() == '""' for value in fields(field)), f"CITATION.cff {field} must be absent or empty")
    require(zenodo["title"] == scalar(titles[0]), "release titles differ")
    require(zenodo["license"] == "MIT OR Apache-2.0", "Zenodo license mismatch")
    for field in ("doi", "publication_date"):
        require(zenodo[field] == "", f"Zenodo {field} must be empty")
    creators = zenodo["creators"]
    require(isinstance(creators, list) and bool(creators), "Zenodo needs creators")
    require(all(creator["orcid"] == "" for creator in creators), "Zenodo creator orcid must be empty")
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"gate: ERROR: release files: {error}")
PYRELEASE

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

# Files outside src/, tests/ and examples/ that a packed test reads (the include list of Cargo.toml).
# A path that ends in "/" allows each file below it. Empty: the packed tests read no such file.
EXTRA = ()
FILES = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
}
FOLDERS = ("src/", "tests/", "examples/", "benches/") + tuple(path for path in EXTRA if path.endswith("/"))
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    sys.exit(f"gate: ERROR: crates.io package: {message}")


try:
    run = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    fail(f"cargo package --list cannot start: {error}")
if run.returncode != 0:
    fail(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
listed = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in listed:
    if path not in FILES and path not in EXTRA and not path.startswith(FOLDERS):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in listed:
        fail(f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in listed:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(listed)} files, archive {size} bytes")
PYPACKAGE

step "crate package: unpack it in a new folder and run its tests with no python3, node or git"
python3 -I - <<'PYUNPACKED'
import glob, os, pathlib, re, shutil, subprocess, sys, tarfile, tempfile

CRATE = "ricemath-energy-basic"
repo = pathlib.Path.cwd()
target = repo / "target" / "package-test"


def fail(message):
    sys.exit(f"gate: ERROR: unpacked package: {message}")


for old in glob.glob(str(repo / "target" / "package" / f"{CRATE}-*.crate")):
    os.remove(old)
run = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
staged = False
# A crate file never carries the [patch.crates-io] table, so while the table points to the checked copy
# the unpacked crate cannot resolve ricemath-core offline: stage from the file list in that case too.
patched = 'vendor/generated/num-core' in (repo / "Cargo.toml").read_text()
if run.returncode != 0 or patched:
    # While a dependency of the [patch.crates-io] table is not yet on crates.io, cargo package cannot
    # resolve it offline. Then the package folder is built from the file list of cargo package --list
    # (the same files), and the patch path points to the checked copy in this repository.
    if run.returncode != 0 and ("failed to select a version for the requirement `ricemath-core" not in run.stderr
            and "no matching package named `ricemath-core` found" not in run.stderr):
        fail(f"cargo package failed (exit {run.returncode}): {run.stderr.strip()}")
    staged = True
    listing = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    if listing.returncode != 0:
        fail(f"cargo package --list failed (exit {listing.returncode}): {listing.stderr.strip()}")
    crates = ["staged"]
else:
    crates = glob.glob(str(repo / "target" / "package" / f"{CRATE}-*.crate"))
if len(crates) != 1:
    fail(f"expected exactly one .crate file, found {len(crates)}")
work = pathlib.Path(tempfile.mkdtemp(prefix="package-test-"))
try:
    unpacked = work / "unpacked"
    unpacked.mkdir()
    if staged:
        version = re.search(r'^version\s*=\s*"([^"]+)"', (repo / "Cargo.toml").read_text(), re.M).group(1)
        root = unpacked / f"{CRATE}-{version}"
        for name in listing.stdout.split():
            if name in ("Cargo.toml.orig", "Cargo.lock") or not (repo / name).is_file():
                continue
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(repo / name, root / name)
        manifest = (root / "Cargo.toml").read_text().replace(
            '"vendor/generated/num-core"', f'"{repo / "vendor" / "generated" / "num-core"}"')
        manifest = re.sub(r"^(members|exclude) = \[.*\]\n", "", manifest, flags=re.M)
        (root / "Cargo.toml").write_text(manifest)
    else:
        with tarfile.open(crates[0], "r:gz") as tar:
            tar.extractall(unpacked, filter="data") if hasattr(tarfile, "data_filter") else tar.extractall(unpacked)
    roots = [p for p in unpacked.iterdir() if p.is_dir() and p.name.startswith(CRATE + "-")]
    if len(roots) != 1:
        fail("the .crate file has no single package folder")
    bin_dir = work / "bin"
    bin_dir.mkdir()
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, bin_dir / tool)
    for tool in ("python3", "node", "git"):
        script = bin_dir / tool
        script.write_text(f"#!/bin/sh\necho '{tool}: not available in the package test' >&2\nexit 127\n")
        script.chmod(0o755)
    env = dict(os.environ, PATH=str(bin_dir), CARGO_TARGET_DIR=str(target))
    # The files of a new unpack carry old mtimes and the same package id, so cargo could reuse a test
    # binary of an earlier unpack (with its folder baked in). Clean the artifacts of this crate first.
    subprocess.run(
        ["cargo", "clean", "--offline", "-p", CRATE], cwd=roots[0], env=env,
        capture_output=True, text=True, check=False,
    )
    test = subprocess.run(
        ["cargo", "test", "--offline"], cwd=roots[0], env=env,
        capture_output=True, text=True, check=False,
    )
    if test.returncode != 0:
        sys.stdout.write(test.stdout)
        sys.stderr.write(test.stderr)
        fail(f"cargo test in the unpacked package failed (exit {test.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print(f"unpacked package: {total} tests passed")
    if total == 0:
        fail("the unpacked package ran 0 tests")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYUNPACKED

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py
step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "sources and methods of the public functions (standard-library check)"
python3 -I tests/bibliography/check_bibliography.py
python3 -I tools/bibliography.py --check

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user-facing text has no task names or plan rows (standard-library check, with self-test)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py
step "pip and npm install lines name no registry version number (standard-library check)"
python3 -I tools/check_install_versions.py --self-test
python3 -I tools/check_install_versions.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "COBOL tests (cobc builds and runs cobol/test)"
cobc --version | head -1 | grep -Eq 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' || fail "required cobc is not GnuCOBOL 3 or later"
cargo build --offline --locked $J --release -p ricemath-energy-basic-capi
bash cobol/test/run.sh
bash cobol/test/run_uncertain.sh
bash cobol/test/run_series.sh
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "Ada coverage: each uncertainty form of the C header has an Ada form or a reason"
cargo test --offline --locked $J --test ada_uncertain_coverage

step "Go coverage: each uncertainty form of the C header has a Go form or a reason"
cargo test --offline --locked $J --test go_uncertain_coverage

step "cargo test"
cargo test --offline --locked $J --workspace

step "SIMD: AVX2 dispatch, scalar fallback, and lint checks"
cargo test --offline --locked $J --features simd
cargo test --offline --locked $J --no-default-features --features simd
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings

step "ARM64 NEON: clippy and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU_AARCH64 -L /usr/aarch64-linux-gnu"
for mode in std no_std; do
  features=(--features simd)
  if [ "$mode" = no_std ]; then features+=(--no-default-features); fi
  cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets "${features[@]}" -- -D warnings
  cargo test --offline --locked $J --target aarch64-unknown-linux-gnu "${features[@]}" --test batch
  cargo test --offline --locked $J --target aarch64-unknown-linux-gnu "${features[@]}" --lib
done

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-energy-basic-capi
mkdir -p target/capi

step "Java: header coverage, strict Java 22 compilation, documentation and replay"
require_tool javac
require_tool java
require_tool javadoc
require_tool jar
mkdir -p target/java target/java-doc
javac --release 22 -parameters -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/energybasic/*.java java/src/test/java/com/ricemath/energybasic/*.java
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/energybasic/*.java
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/java/reference.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.energy-basic.lib="$PWD/target/release/libricemath_energy_basic_capi.so" -cp target/java com.ricemath.energybasic.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.energy-basic.lib="$PWD/target/release/libricemath_energy_basic_capi.so" -cp target/java com.ricemath.energybasic.ReplayTest target/java/reference.tsv
java -cp target/java com.ricemath.energybasic.MeasuredTest
java --enable-native-access=ALL-UNNAMED -Dricemath.energy-basic.lib="$PWD/target/release/libricemath_energy_basic_capi.so" -cp target/java com.ricemath.energybasic.UncertainTest tests/data/uncertain_reference.tsv
java --enable-native-access=ALL-UNNAMED -cp target/java com.ricemath.energybasic.LoaderTest "$PWD/target/release/libricemath_energy_basic_capi.so"
# Jar for this platform: classes plus native/<os>-<arch>/<file>; replay with no library property or path.
JAVA_ARCH=$(java -XshowSettings:properties -version 2>&1 | sed -n 's/^ *os.arch = //p')
case "$JAVA_ARCH" in amd64) JAVA_ARCH=x86_64 ;; arm64) JAVA_ARCH=aarch64 ;; esac
rm -rf target/java-jar
mkdir -p "target/java-jar/native/linux-$JAVA_ARCH"
cp target/release/libricemath_energy_basic_capi.so "target/java-jar/native/linux-$JAVA_ARCH/"
jar --create --file target/energy-basic.jar -C target/java com -C target/java-jar native
env -u RICEMATH_ENERGY_BASIC_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp target/energy-basic.jar com.ricemath.energybasic.ReplayTest target/java/reference.tsv
python3 -I java/check_pom.py
grep -q "tags: \['v\*'\]" .github/workflows/maven.yml || fail "maven.yml must publish only on a v* tag"
if grep -Eq '^\s*(-\s*)?uses:\s+ricemath/' .github/workflows/maven.yml; then fail "maven.yml must not use a ricemath workflow"; fi

step "C#: build with no package source, format check, header coverage, replay and threads"
require_tool dotnet
mkdir -p target/csharp
dotnet build csharp/tests/EnergyBasic.Tests.csproj --nologo -v q
grep -q "tags: \['v\*'\]" .github/workflows/nuget.yml || fail "nuget.yml must publish only on a v* tag"
if grep -Eq '^\s*(-\s*)?uses:\s+ricemath/' .github/workflows/nuget.yml; then fail "nuget.yml must not use a ricemath workflow"; fi
dotnet format csharp/src/RiceMath.EnergyBasic.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/EnergyBasic.Tests.csproj --verify-no-changes --no-restore
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/csharp/reference.tsv
RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" dotnet target/csharp/bin/EnergyBasic.Tests/debug/EnergyBasic.Tests.dll target/csharp/reference.tsv capi/include/ricemath_energybasic.h csharp/README.md tests/data/uncertain_reference.tsv

step "C#: NuGet package for this platform, metadata check, replay from the package alone"
case "$(uname -m)" in aarch64|arm64) CS_ARCH=arm64 ;; *) CS_ARCH=x64 ;; esac
CS_RID="linux-$CS_ARCH"
CS_STAGE="$PWD/target/csharp-native"
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
mkdir -p "$CS_STAGE/runtimes/$CS_RID/native" target/nupkg
cp target/release/libricemath_energy_basic_capi.so "$CS_STAGE/runtimes/$CS_RID/native/"
dotnet pack csharp/src/RiceMath.EnergyBasic.csproj --nologo -v q -c Release "-p:NativeStage=$CS_STAGE" "-p:ArtifactsPath=$PWD/target/csharp-pack" -o target/nupkg
python3 -I - "$CS_VERSION" "$CS_RID" <<'PYNUPKG'
import sys, zipfile, re
version, rid = sys.argv[1], sys.argv[2]
z = zipfile.ZipFile(f"target/nupkg/RiceMath.EnergyBasic.{version}.nupkg")
names = z.namelist()
nuspec = z.read("RiceMath.EnergyBasic.nuspec").decode()
def field(tag):
    m = re.search(rf"<{tag}[^>]*>([^<]*)</{tag}>", nuspec)
    return m.group(1) if m else None
assert field("id") == "RiceMath.EnergyBasic", "package id"
assert field("version") == version, f"package version {field('version')} is not {version}"
assert field("license") == "MIT OR Apache-2.0", "licence expression"
assert field("readme") == "README.md" and "README.md" in names, "readme"
assert re.search(r'<repository [^>]*url="https://github.com/ricemath/', nuspec), "repository url"
assert field("projectUrl") in ("https://ricemath.com", "https://ricemath.com/"), "project url"
assert "<dependency " not in nuspec, "the package has a dependency"
assert any(n.startswith(f"runtimes/{rid}/native/") for n in names), "native library"
assert any(n.endswith("RiceMath.EnergyBasic.dll") for n in names) and any(n.endswith("RiceMath.EnergyBasic.xml") for n in names), "assembly and XML documentation"
print("nupkg metadata ok")
PYNUPKG
bash csharp/replay_package.sh target/nupkg target/csharp-replay
bash csharp/pack.sh

step "C library: header names equal the exported symbols"
sed -n 's/.*[ *]\(rm_energybasic_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_energybasic.h capi/include/ricemath_energybasic_uncertain.h | sort > target/capi/header.names
nm -g --defined-only target/release/libricemath_energy_basic_capi.a 2>/dev/null | awk '$2 == "T" && $3 ~ /^rm_energybasic_/ { print $3 }' | sort > target/capi/symbols.names
test -s target/capi/header.names
diff -u target/capi/header.names target/capi/symbols.names

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_energybasic.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_energybasic.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c++ -

step "C library: no_std static library (thumbv7em-none-eabihf)"
cargo rustc --offline --locked $J --release -p ricemath-energy-basic-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_energy_basic_capi.a

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/propagate.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/capi/propagate
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/measured.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/capi/measured
target/capi/measured
target/capi/propagate

step "Fortran: generated files current, build with warnings as errors, measured generics tests"
python3 -I tools/gen_fortran_uncertain.py --check
if command -v gfortran >/dev/null 2>&1; then
  bash fortran/test/run.sh target/fortran
else
  echo "gfortran is missing: the Fortran build is skipped"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_energy_basic_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-energy-basic-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_energy_basic_wasm.wasm target/wasm/ricemath_energy_basic_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_energy_basic_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results > target/wasm/fixture_results.tsv
# The wasm replay also takes the 5R1C rows; the Excel tests read the default file above.
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/wasm/fixture_results_x24.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_energy_basic_wasm.wasm < target/wasm/fixture_results_x24.tsv
node wasm/tests/whole_task.mjs target/wasm/ricemath_energy_basic_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_energy_basic_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual
node --test wasm/tests/readme.mjs
step "WebAssembly: measured inputs"
python3 -I tools/gen_wasm_uncertain.py --check
node wasm/tests/uncertain.mjs target/wasm/ricemath_energy_basic_wasm.wasm

step "Python: ruff check and ruff format --check (python/)"
ruff check --config python/ruff.toml python && ruff format --config python/ruff.toml --check python

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results > target/python/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/python/x24_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" RICEMATH_ENERGY_BASIC_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_ENERGY_BASIC_X24_RESULTS="$PWD/target/python/x24_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Notebook: deterministic generation, stored output replay and regression tests"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" python3 tools/gen_notebook.py --check
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" python3 tools/check_notebook.py
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" node --test tests/notebook.mjs

step "Python: maturin wheel build, install and replay through pyo3"
if command -v maturin >/dev/null 2>&1; then
  rm -rf target/wheels target/wheel-venv target/wheel-run
  mkdir -p python/pyrmathenergybasic/_lib target/wheels
  cp target/release/libricemath_energy_basic_capi.so python/pyrmathenergybasic/_lib/
  bash tools/python/stage_licences.sh
  (cd python && maturin build --release --offline --locked -q -o ../target/wheels)
  python3 -I tools/python/check_wheel_licences.py target/wheels
  [ "$(find target/wheels -name '*.whl' | wc -l)" = 1 ] || fail "expected exactly one wheel in target/wheels"
  WHEELS=$(find target/wheels -name 'pyrmathenergybasic-0.1.2-*abi3*.whl')
  [ "$(printf '%s\n' "$WHEELS" | grep -c .)" = 1 ] || fail "expected one pyrmathenergybasic-0.1.2 abi3 wheel"
  case "$WHEELS" in *-any.whl) fail "the wheel must be platform specific, not -any" ;; esac
  python3 -I -m zipfile -l "$WHEELS" | grep -q 'pyrmathenergybasic/_lib/' || fail "the wheel does not hold pyrmathenergybasic/_lib/"
  python3 -I -m zipfile -l "$WHEELS" | grep -q 'pyrmathenergybasic/_native_pyo3' || fail "the wheel does not hold the pyo3 module"
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEELS"
  mkdir -p target/wheel-run
  ROOT_DIR="$PWD"
  (cd target/wheel-run && env -u RICEMATH_ENERGY_BASIC_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_ENERGY_BASIC_RESULTS="$ROOT_DIR/target/python/fixture_results.tsv" \
    RICEMATH_WHEEL_INSTALLED=1 \
    "$ROOT_DIR/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
      "$ROOT_DIR/python/tests/test_backend_select.py" "$ROOT_DIR/python/tests/test_replay.py")
else
  echo "SKIPPED: setuptools or wheel is not installed"
fi

step "Python: source package holds the Rust sources and no built library; install with no C library"
python3 -I tools/gen_keep.py --check
require_tool maturin
{
  SDIST_DIR="$PWD/target/sdist"
  mkdir -p "$SDIST_DIR"
  find "$SDIST_DIR" -name '*.tar.gz' -delete
  bash tools/python/build_sdist.sh "$SDIST_DIR" >/dev/null
  python3 -I - "$SDIST_DIR" <<'PYSDIST'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit("gate: ERROR: expected one source package in " + sys.argv[1])
with tarfile.open(archives[0]) as archive:
    names = [member.name.split("/", 1)[1] for member in archive.getmembers() if "/" in member.name]
for suffix in (".so", ".dylib", ".dll", ".a", ".lib", ".pyd"):
    bad = [name for name in names if name.endswith(suffix)]
    if bad:
        sys.exit("gate: ERROR: the source package holds a built file: " + bad[0])
for needed in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "Cargo.lock", "python/pyo3/Cargo.lock",
               "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs", "capi/src/lib.rs", "src/lib.rs"):
    if needed not in names:
        sys.exit("gate: ERROR: the source package lacks " + needed)
PYSDIST
  bash tools/python/sdist_install_check.sh "$SDIST_DIR" "$PWD/target/python/fixture_results.tsv"
}
cargo check --offline --locked --quiet --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml

step "Python: pyo3 module build, clippy and tests (python/pyo3)"
cargo clippy --offline --locked --quiet --all-targets --manifest-path python/pyo3/Cargo.toml -- -D warnings
python3 -m pytest -q -p no:cacheprovider python/pyo3/tests

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
mkdir -p target/go-cache target/xdg-cache
export GOCACHE="$PWD/target/go-cache"
export XDG_CACHE_HOME="$PWD/target/xdg-cache"

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
(cd go && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  name=$(basename "$copy")
  cmp -s "$copy" "tests/fixtures/$name" || fail "fixture copy differs: $copy and tests/fixtures/$name"
done
for original in tests/fixtures/values*.tsv; do
  test -f "go/testdata/fixtures/$(basename "$original")" || fail "fixture copy missing: go/testdata/fixtures/$(basename "$original")"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
# Wait for a golangci-lint of another check on the same box instead of failing.
(cd go && golangci-lint run --allow-serial-runners --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
cp -R go "$tmp/go"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/energy-basic
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

export RICEMATH_ADA_OBJ="$PWD/target/ada"
# The gnatcheck tool may be in a folder that is not on the default PATH. When it is not found, the step keeps its SKIPPED line.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
ada_have() { command -v "$1" >/dev/null 2>&1; }

step "Ada: build with warnings as errors (ada/)"
ada_have gprbuild || fail "required tool gprbuild is missing; Ada build cannot run"
gprbuild -p -q -P ada/ricemath_energy_basic.gpr

step "Ada: gnatformat --check"
if ada_have gnatformat; then
  gnatformat --check -P ada/ricemath_energy_basic.gpr
else
  echo "SKIPPED: gnatformat is missing; Ada format check"
fi

step "Ada: gnatcheck with ada/gnatcheck.rules"
if ada_have gnatcheck; then
  # gnatcheck -q prints nothing on a finding; its findings are in gnatcheck.out in the object folder.
  # Remove an old file first, so that this run cannot print findings of an earlier run.
  gnatcheck_out="$RICEMATH_ADA_OBJ/lib/gnatcheck.out"
  gnatcheck_log="$RICEMATH_ADA_OBJ/gnatcheck.stdout"
  mkdir -p "$RICEMATH_ADA_OBJ/lib"
  rm -f "$gnatcheck_out" "$gnatcheck_log"
  if ! gnatcheck -q -P ada/ricemath_energy_basic.gpr -rules -from="$PWD/ada/gnatcheck.rules" >"$gnatcheck_log" 2>&1; then
    echo "gnatcheck found rule violations. Findings (source file, line, column and rule text):"
    if [ -f "$gnatcheck_out" ] && grep -E '^[^[:space:]]+:[0-9]+:[0-9]+:' "$gnatcheck_out"; then
      :
    else
      echo "no finding with a source file, line and column was found in: $gnatcheck_out"
      echo "output of gnatcheck:"
      cat "$gnatcheck_log"
    fi
    fail "Ada rule check (gnatcheck with ada/gnatcheck.rules) failed"
  fi
else
  echo "SKIPPED: gnatcheck is missing; Ada rule check"
fi

step "Ada: gnatprove level 2 on the SPARK units"
if ada_have gnatprove; then
  gnatprove -P ada/ricemath_energy_basic.gpr --level=2 --warnings=error -q
else
  echo "SKIPPED: gnatprove is missing; Ada proof"
fi

step "Ada: AUnit tests for Float and Long_Float"
# AUnit is found through GPR_PROJECT_PATH. Keep the value that is set and add the usual folders.
for gpr_dir in /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
  case ":${GPR_PROJECT_PATH:-}:" in
    *":$gpr_dir:"*) ;;
    *) GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$gpr_dir" ;;
  esac
done
export GPR_PROJECT_PATH
ada_require() { ada_have "$1" || fail "required tool $1 is missing; Ada tests cannot run"; }
ada_require gprbuild
gprls -P aunit >/dev/null 2>&1 || fail "AUnit is missing: no aunit.gpr on GPR_PROJECT_PATH=$GPR_PROJECT_PATH"
# A clean build folder: gprbuild does not rebuild when only a compiler switch changes.
rm -rf "$RICEMATH_ADA_OBJ"
gprbuild -p -q -P ada/tests/ricemath_energy_basic_tests.gpr || fail "Ada test build failed"
# Run from the repository root: the tests read tests/fixtures/. The exit status is kept, not piped.
ada_log=$(mktemp)
if ! "$RICEMATH_ADA_OBJ/bin/run_tests" >"$ada_log" 2>&1; then
  cat "$ada_log"
  rm -f "$ada_log"
  fail "Ada tests did not pass (non-zero exit status)"
fi
cat "$ada_log"
grep -q 'Successful' "$ada_log" || { rm -f "$ada_log"; fail "Ada tests printed no pass count"; }
rm -f "$ada_log"

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(perl_files | grep '\.pm$'); do
  # podchecker exits 2 when a file has no POD at all; such a file has nothing to check.
  if grep -qE '^=[a-zA-Z]' "$f"; then
    podchecker -warnings -warnings "$f"
  else
    echo "$f does not contain any pod commands."
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $(perl_files)
bad_critic=$(grep -nE '## *no critic' $(perl_files) | grep -vE '## *no critic *\([A-Za-z]+::[A-Za-z:]+\) -- .+' || true)
if [ -n "$bad_critic" ]; then
  echo "$bad_critic"
  echo "FAIL: a '## no critic' line needs a named policy and ' -- ' reason"
  exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-energy-basic-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_PERL_REQUIRE_NATIVE=1 RICEMATH_ENERGY_BASIC_LIB="$PWD/target/release/libricemath_energy_basic_capi.so" RICEMATH_ENERGY_BASIC_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball test outside the repository"
perl_src="$PWD/perl"
perl_lib="$PWD/target/release/libricemath_energy_basic_capi.so"
perl_build=$(mktemp -d)
perl_unpack=$(mktemp -d)
cp -r "$perl_src/." "$perl_build/"
(cd "$perl_build" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$perl_build/Math-RiceMath-EnergyBasic-v0.1.2.tar.gz" -C "$perl_unpack"
(cd "$perl_unpack/Math-RiceMath-EnergyBasic-v0.1.2" && perl Makefile.PL && RICEMATH_ENERGYBASIC_LIB="$perl_lib" make test)
rm -rf "$perl_build" "$perl_unpack"

step "R: generated files match the C header (r/)"
python3 -I r/tools/gen_r.py --check

step "R: install the package, example output as in r/README.md, testthat"
rm -rf target/r
mkdir -p target/r/pkg target/r/lib
cp -r r/. target/r/pkg/
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results > target/r/fixture_results.tsv
RICEMATH_ENERGY_BASIC_INCLUDE="$PWD/capi/include" RICEMATH_ENERGY_BASIC_STATICLIB="$PWD/target/release/libricemath_energy_basic_capi.a" R CMD INSTALL --library=target/r/lib target/r/pkg
R_LIBS="$PWD/target/r/lib" Rscript r/examples/example.R > target/r/example.actual
diff -u r/examples/example.out target/r/example.actual
RICEMATH_ENERGY_BASIC_RESULTS="$PWD/target/r/fixture_results.tsv" R_LIBS="$PWD/target/r/lib" Rscript -e 'library(testthat); library(ricemath.energybasic); test_dir("r/tests/testthat", package = "ricemath.energybasic", load_package = "installed", stop_on_failure = TRUE)'

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" --brief matlab/; fi
done
if grep -rnE 'mh:ignore_style|pragma Justify' matlab/ --include='*.m' | grep -vE 'mh:ignore_style -- .+|pragma Justify\(mh_metric, "[^"]+", "[^" ]([^"]*)"\);'; then
  echo "FAIL: MATLAB lint exceptions need a reason"; exit 1
fi

step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
OCTAVE_INC=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$OCTAVE_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$OCTAVE_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --includes-file=<(printf '%s\n' "$OCTAVE_INC/mex.h") matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-energy-basic-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_energy_basic_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_energybasic_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/matlab/fixture_results.tsv
RICEMATH_ENERGY_BASIC_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
  python3 -I tools/gen_excel_uncertain.py --check
else
  echo "SKIPPED: excel/tools/addin.mjs is missing; functions.json"
fi

step "Excel XLL: every uncertainty form of the C header has a _U function"
python3 -I tools/check_xll_uncertain.py
python3 -I tools/check_xll_uncertain.py --selftest

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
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

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is missing; manifest check"
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_ENERGY_BASIC_WASM="$PWD/target/wasm/ricemath_energy_basic_wasm.wasm" RICEMATH_ENERGY_BASIC_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is missing; add-in build"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-energy-basic-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-energy-basic-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/^note: native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_energy_basic_capi.a"
# Thread-local result storage needs GCC runtime support inside the XLL.
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_energybasic.xll
"$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --x24 > target/xll/fixture_results.tsv
mkdir -p target/xll/runtime
XDG_RUNTIME_DIR="$PWD/target/xll/runtime" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_energybasic.xll target/xll/fixture_results.tsv tests/fixtures
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
