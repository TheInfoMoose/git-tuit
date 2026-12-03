## Problem Description
git2-hooks/src/lib.rs:89-99 and src/popups/commit.rs:242-255 — COMMIT_EDITMSG read-back checks std::fs::symlink_metadata then calls File::open by path without O_NOFOLLOW/O_NONBLOCK or post-open file.metadata()?.is_file() validation, leaving a TOCTOU window for symlink/FIFO replacement between lstat and open.

## Reproduction Steps
1. Inspect `git2-hooks`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `git2-hooks`
