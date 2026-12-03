## Problem Description
Phase 19 review F1 (regression): cargo deny --offline check exits 2 (bans FAILED) with 7 duplicate crate errors introduced by gix 0.91.0 (gix-path 0.12.2 vs 0.14.2 via git2-hooks/Cargo.toml:18, gix-trace, gix-validate, jiff, lock_api, parking_lot, parking_lot_core) plus 9 unmatched heapless advisory ignores in deny.toml:23-31. Bump git2-hooks/Cargo.toml gix-path to 0.14 and reconcile remaining transitive duplicates and ignores in deny.toml with re-staged STEP 19D.

## Reproduction Steps
1. Inspect `git2-hooks`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `git2-hooks`
