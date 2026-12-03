## Problem Description
Phase 19 review F7 (old bug, pre-existing): sibling asyncgit background worker threads still call .expect(...) on fetch/channel send (asyncgit/src/commit_files.rs:111-118, blame.rs:145, diff.rs:149, pull.rs:109-119, push.rs:120-130, push_tags.rs:105-113, remote_progress.rs:86-89), triggering gitui's fatal panic hook on fetch or channel errors. Replace .expect(...) with log::error!(...) and ensure pending counters decrement on error.

## Reproduction Steps
1. Inspect `crates/asyncgit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/asyncgit`
