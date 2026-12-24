Run 27: gate failed on C lint cognitive complexity of check_errors in capi/tests/measured.c.
Cause: CHECK macro expands to an if per check. Fix: CHECK calls a function check_fn, so no branch per use.
Next: run fast checks (gate C lint step if runnable), commit.
