# Independent language lint and its selection/error regression tests.
step "Language lint: all folders"
sh tools/lint.sh --all
step "Language lint: selection and failure regression tests"
node --test tests/lint-script.mjs
