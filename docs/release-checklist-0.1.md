# Release 0.1 owner checklist

Nothing has been published. Complete these steps for the first publish:

1. Check the MIT OR Apache-2.0 licence files and notices.
2. Review the release, then remove `publish = false` in `Cargo.toml`.
3. Review `cargo package --list` output.
4. Run `cargo publish --dry-run`.
5. Create and push the 0.1.0 tag when ready.

## Open points from PLAN.md

- The method forms in adjustment 3 were written from memory and were not checked against sources.
- Adjustment 1 makes infiltration coefficients caller inputs; no handbook or standard tables are included.

## Gate

The gate result must be recorded after running `tools/gate.sh` on the release head.
