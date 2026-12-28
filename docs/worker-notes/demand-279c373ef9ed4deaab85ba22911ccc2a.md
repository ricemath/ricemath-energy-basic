I will inspect the repository rules and the listed lint sites, then repair the duplicate wrappers without changing public signatures.
I will preserve numerical operation order and existing public-signature lint exceptions.
I will run focused lint and Python/backend checks from the declared gate; the session explicitly excludes the full gate.
Inspection found the private helper already grouped into a dataclass, documented public-signature exceptions unchanged, and no listed-file baseline entries. The remaining post-check issue is duplicate public year-wrapper bodies; I will share their construction through a factory and verify both precisions.
Replaced the two year-wrapper bodies with one factory that retains explicit Python parameters and selects precision in a closure. Initial focused tests passed their behavior cases; lint identified two new line wraps, now fixed with the project formatter.
