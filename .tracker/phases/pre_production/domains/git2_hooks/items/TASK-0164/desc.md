## Problem Description
git2-hooks/src/hookspath.rs:428-466 — t18a_spawn_retries_on_executable_file_busy only invokes the private helper spawn_with_etxtbsy_retry with synthetic closures and never exercises HookPaths::run_hook* / run_command. Add a Linux test that holds a hook script open for writing briefly in a background thread while invoking hooks_pre_commit / HookPaths::run_hook to prove run_command wires the retry helper.

## Reproduction Steps
1. Inspect `git2-hooks`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `git2-hooks`
