Will inspect the repository rules and existing assistant checker before changing the reported type error.
Will preserve the checker behavior and metadata while fixing the pyright finding without lint exceptions.
Will run focused assistant tests and relevant Python lint checks; the factory runs the full gate.
Confirmed the reported _asdict access; changed it to guarded dynamic lookup and extended the existing Node conversion test with nested named tuples and ordinary tuples.
Assistant gate step and all five Node tests passed, including installed-wheel resource equality. Pyright passed; Ruff rejected constant getattr, so switched to lookup with a default and will recheck both.
