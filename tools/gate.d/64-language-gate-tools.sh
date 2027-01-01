# Missing language compilers and runtimes must fail their own gate scripts.
step() { printf '\n== %s\n' "$*"; }
step "Language gates: missing tools fail clearly"
bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

failed=0
for pair in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $pair
  folder=$1
  tool=$2
  output="$PWD/target/language-gate-tools/$folder.out"
  status=0
  PATH="$bin" bash "$PWD/$folder/gate.sh" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    echo "Language gate tool check failed for $folder (status $status)" >&2
    cat "$output" >&2
    failed=1
  fi
done

if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo "Language gate scripts contain a skipped check" >&2
  failed=1
fi

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "Language gate tools: missing-tool checks are correct"
