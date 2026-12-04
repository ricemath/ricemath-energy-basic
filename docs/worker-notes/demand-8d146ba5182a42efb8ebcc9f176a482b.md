Implement the Excel metadata, manifest, shared runtime registration and build in the named Excel paths.
Read the plan and existing wrappers first; write failing Node tests before implementation.
Keep the generator deterministic and dependency free, and validate the runtime registration against generated ids.
Run focused Excel checks and the repository gate; leave git writes to the launcher.
Wrote metadata drift, missing documentation, registration coverage and invalid-manifest tests first; they fail because the add-in script is absent. External documentation is unavailable under the network and provenance/path restrictions; using local interfaces without importing external files.
