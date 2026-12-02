## Problem Description
`git2-hooks/src/hookspath.rs:250` — parallel hook tests on Linux intermittently fail with `Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }` when one thread calls `Command::spawn` while another thread has a hook script open for writing in `create_hook_in_path` (introduced after STEP 17C removed the `chmod` subprocess) — suggested fix: retry `Command::spawn` briefly on `ErrorKind::ExecutableFileBusy` in `HookPaths::run_hook_os_str_with_stdin`.
Kind: bug
Found during: STEP 17D (Neon)

## Reproduction Steps
1. `for i in 1 2 3 4 5; do cargo test -p git2-hooks --locked -q; done`
2. Observe: `Io(Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" })` in random hook tests (`test_pre_commit_fail_bare`, `test_other_path`, `test_smoke`, `test_pre_commit_py`, `test_pre_commit_sh`).

## Fix Log & Agent Notes
