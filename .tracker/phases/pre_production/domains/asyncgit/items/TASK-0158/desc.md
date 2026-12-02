## Problem Description
asyncgit/src/sync/config.rs:185-226 — t17a_global_config_ignores_repo_local only asserts get_global_config_string returns None, and t17a_config_reader_reads_standalone_config_file calls private get_config_string_from_config directly. A stubbed get_global_config_string returning Ok(None) would pass all tests. Add an isolated child-process test (setting HOME/GIT_CONFIG_GLOBAL in the child) verifying get_global_config_string returns Ok(Some(...)) from global config while still ignoring repo-local config.

## Reproduction Steps
1. Inspect `asyncgit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `asyncgit`
