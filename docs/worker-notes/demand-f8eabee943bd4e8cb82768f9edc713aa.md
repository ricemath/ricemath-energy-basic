Continue the existing lint-script implementation at the assigned head.
Inspect project instructions and retained lint and gate regression failures.
Correct only task-scoped sources and checks; preserve existing lint strength.
Run focused regression tests, all-language lint, and packaged test checks; leave the whole gate to the factory.
Focused Node checks passed (98 tests); retained Excel command and six skip guards verified. Corrected the reviewed perltidy spacing in perl/t/21-dist.t; all-language lint is running.
Perl formatting corrected without weakening the linter; started the distribution test and isolated-HOME lint regression checks. Full gate remains reserved for factory merge tests.
