## Problem Description
Phase 19 review F6 (new defect, doc drift): README.md:229 and tombi.toml:5 still document MSRV 1.88 after STEP 19B bumped workspace manifests, .clippy.toml, and .github/workflows/ci.yml to 1.95. Update both to 1.95.

## Reproduction Steps
1. Inspect `crates/git_tuit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/git_tuit`
