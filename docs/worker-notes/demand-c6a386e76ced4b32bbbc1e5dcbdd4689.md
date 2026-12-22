Read the plan and repository constraints before changing the Java binding.
Address the reported generator complexity and the 3000-line change budget.
Keep the public Java API and replay coverage, then run focused checks and the declared gate.
Identified repeated per-call scaffolding and an oversized generator; refactor shared scalar invocation while retaining typed methods and all validation.
Shared scalar invocation compiles with strict Java 22 checks and warning-free Javadoc; focused coverage, replay, loader and concurrency tests run next.
