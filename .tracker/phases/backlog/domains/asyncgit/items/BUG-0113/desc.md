## Problem Description
Phase 19 review F5 (new defect, cosmetic): asyncgit/src/error.rs:11,107-108 wraps GixError::Gix (gix error: {0}) inside Error::Gix (gix error:{0}), formatting as 'gix error:gix error: <inner>'. Change GixError::Gix to #[error("{0}")] or inline gix::Error directly in Error::Gix.

## Reproduction Steps
1. Inspect `crates/asyncgit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/asyncgit`
