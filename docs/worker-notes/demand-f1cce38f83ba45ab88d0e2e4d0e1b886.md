Plan: edit matlab/tests/run_tests.m so a file with fewer passes than tests prints file name + counts, then reruns test(file,"verbose"). Return value unchanged. Verify by a temporary break of an expected value, then restore. Only that file changes.
Ran temp check (target/runner_check) in octave: failing file printed, verbose rerun shown, return value checked.
