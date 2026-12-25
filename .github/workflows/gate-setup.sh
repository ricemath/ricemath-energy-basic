#!/usr/bin/env bash
# Install CI prerequisites before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_BUILD_JOBS=2
export GOFLAGS="-p=2"
export GOMAXPROCS=2
# Use one archive date for all system package versions.
# Keep the signed Ubuntu archive and disable only the expired date check.
apt_sources=$(mktemp)
trap 'unlink "$apt_sources"' EXIT
for suite in noble noble-updates noble-security; do
  printf 'deb [check-valid-until=no signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://snapshot.ubuntu.com/ubuntu/20261201T000000Z %s main restricted universe multiverse\n' "$suite" >> "$apt_sources"
done
apt_options=(-o "Dir::Etc::sourcelist=$apt_sources" -o Dir::Etc::sourceparts=-)
sudo apt-get "${apt_options[@]}" update
sudo apt-get "${apt_options[@]}" install -y binutils build-essential clang-tidy cppcheck gnucobol \
  gcc-aarch64-linux-gnu gcc-mingw-w64-x86-64 qemu-user-static libffi-platypus-perl octave-dev libperl-critic-perl \
  libtest2-suite-perl octave perltidy python3-venv r-base r-cran-testthat wine wine64
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 \
  maturin==1.16.0 pip==25.1.1 setuptools==78.1.1 wheel==0.46.3
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# Match the gate's Office.js tool directory; keep downloads outside the gate.
js_tools="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$js_tools" --no-audit --no-fund \
  typescript@5.9.3 eslint@9.39.5 prettier@3.10.1 @types/node@22.20.7 typescript-eslint@8.74.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
