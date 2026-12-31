Continue the existing implementation and resolve the retained generated-document findings.
Read the repository plan and rules, then compare Kotlin and PHP generated documentation.
Regenerate through the owning tools and run the affected gate steps within the session limit.
The full gate is reserved for the factory because its duration exceeds this session budget.
Kotlin generation already matches; PHP --check reproduced the retained failure. Regenerated php/README.md through tools/gen_php.py; both generation checks and page self-tests/check now pass. Next run the PHP package gate and repository basics checks.
The PHP package gate is building the native dependency. The standalone basics check found the generated bibliography page absent; generated it with tools/bibliography.py --write, matching the full gate prerequisite, then reran checks. No tracked build files remain under target-ci.
