# Worker notes: ENERGY-GITHUB-GATE-USES-THE-FIXED-IMAGE

- Plan: replace the one digest of ghcr.io/ricemath/ricemath-gate in .github/workflows/ with the fixed digest ad930e5e...
- Found one use: .github/workflows/ci.yml:16 (old digest a4e8213b...).
- Then verify with grep and run node --test on .github/workflows/gate-prerequisites.mjs if present.
- Last line: done, commit made, no push.
