## Problem Description
Imported from roadmap step `STEP 19B`: Eliminate heapless 0.8 From the Dependency Graph (BUG-0060, RUSTSEC-2026-0574..0582)
- Step ID: `STEP 19B`
- Command: `/boost`
- Roadmap order: 2
- Target files:
  - `asyncgit/Cargo.toml`
  - `Cargo.toml`
  - `Cargo.lock`
  - `asyncgit/src/*.rs`
  - `asyncgit/src/sync/*.rs`
  - `.clippy.toml`
  - `.github/workflows/ci.yml`

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
