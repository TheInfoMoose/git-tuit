## Problem Description
Phase 21 review F3 (src/ui/style.rs:705-723, 1794-1885): t21c_* tests only exercise base: "amber". Add tests in src/ui/style.rs covering base: "classic" and baseless theme.ron files with bright, rule, selection, dim roles and explicit per-field overrides so roles.bright.is_some() and roles.rule.is_some() fallback guards in apply_classic_patch are verified.

## Reproduction Steps
1. Inspect `crates/git_tuit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/git_tuit`
