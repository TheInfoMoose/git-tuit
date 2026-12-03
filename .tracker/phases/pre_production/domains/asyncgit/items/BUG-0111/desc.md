## Problem Description
Phase 19 review F3 + folded F4 (new defect + test defect): asyncgit/src/revlog.rs:171-192 pins current_head before spawning rayon worker and does not clear it when fetch_helper returns Err(e), causing subsequent AsyncLog::fetch() calls to return FetchStatus::NoChange forever until HEAD moves (also pending stays true on pre-spawn error at lines 160-174). Clone current_head into worker and reset to None on Err(e), guard pre-spawn pending reset, and add unit tests for fetch error recovery and disconnected-channel notify.

## Reproduction Steps
1. Inspect `asyncgit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `asyncgit`
