I will inspect the existing POD change and the reported 400-line budget.
I will keep executable library code unchanged and retain the required POD checks.
I will reduce redundant documentation and test code, then run focused Perl tests and the gate.
Reduced 60 repeated precision entries to paired headings and kept separate usage examples. Next: verify POD coverage and lints.
Focused POD test passes (136 checks); perlcritic and perltidy pass. Full gate started; executable library code matches the task base byte for byte.
Regression proof: the new POD test rejects the original task-base documentation in an isolated copy. Current net diff is below 400 lines.
