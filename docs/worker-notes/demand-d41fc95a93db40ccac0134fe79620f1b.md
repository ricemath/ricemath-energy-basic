# Worker notes: demand-d41fc95a93db40ccac0134fe79620f1b

- Goal: resolve the merge conflict in docs/pages/functions.md (base origin/dev-003 into this branch), keep both sides' intent, no conflict markers.
- Found one hunk (`batch_kernel`, around line 353). Kept HEAD's kernel-name opening line and dev-003's "More detail" and "How it fits" lines.
- Verified: marker grep returns no matches in docs/pages/functions.md.
- Left for the launcher: it commits the resolved tree. No git add/commit run by me.
