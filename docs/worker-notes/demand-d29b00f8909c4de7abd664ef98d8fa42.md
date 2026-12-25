Plan: fix the words in src/fit.rs and related comments, then add tools/check_user_text.py with self-test and a gate step. Run only the focused checks.
- 09:33 checker tools/check_user_text.py already in HEAD; ruff lint fails on it; fixing src headers + ruff
- 09:34 src headers and ruff fixed; checker ok; committing
- 09:34 last line: done; focused checks passed; whole gate left to factory
