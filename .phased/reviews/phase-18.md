# Phase 18 review

Range: `61a6d0f78b1cb8647defc1b0c6926db67af4a78a..a8f04dbb906b6d8131934368eaac2af92a6776a8`

## Independent pass

1. **`src/popups/externaleditor.rs:216-369`** — `regression`
   - **Trigger:** On Unix, an editor command containing unquoted shell operators or command substitutions without surrounding whitespace inside a leading `VAR=...` token or `~/...` token — e.g. `FOO=1;./fake_editor vi`, `FOO=1&&./fake_editor vi`, `FOO=$(./fake_editor) vi`, ``FOO=`./fake_editor` vi``, `~/bin/nvim;./fake_editor`, or a leading `PATH` override such as `PATH=.:/usr/bin fake_editor`.
   - **Effect:** `next_shell_word` only terminates a word on whitespace, never on unquoted shell operators (`;`, `&`, `|`) or command substitutions (`$(...)`, `` `...` ``). Once `VAR=` is seen it marks the entire whitespace-delimited token `is_env_assignment = true`, causing `extract_unix_editor_executable` to skip it and validate only the next word (`vi` or `fake_editor`); similarly, `~/bin/nvim;./fake_editor` keeps `unquoted_tilde_prefix = true` and passes `validate_editor_executable`. When `run_editor_with_path` executes `sh -c "{editor} \"$@\""`, the shell executes `./fake_editor` from `work_dir` (or re-poisons `PATH` after `sanitize_path` stripped `.` and runs `work_dir/fake_editor`). All of these inputs were rejected at `61a6d0f7` because their first whitespace-delimited token contained `/` and was not absolute. Conversely, an unspaced safe command like `FOO=1;vi` is consumed as a single env assignment and fails with `"editor command has no executable"`.

2. **`git2-hooks/src/lib.rs:89-99` and `src/popups/commit.rs:242-255`** — `new defect`
   - **Trigger:** Replacing `<git_dir>/COMMIT_EDITMSG` with a symlink or FIFO in the window between `std::fs::symlink_metadata` and `File::open` during read-back (e.g., by a concurrent process or background helper spawned by a hook/editor).
   - **Effect:** Unlike creation (which atomically uses `OpenOptions::create_new(true)`), read-back performs a non-atomic `symlink_metadata` check followed by a path-based `File::open` without `O_NOFOLLOW` / `O_NONBLOCK` (and without checking `file.metadata()?.is_file()` on the opened handle), leaving a TOCTOU window where `File::open` can follow a swapped symlink or block on a FIFO.

3. **`git2-hooks/src/hookspath.rs:428-466`** — `test defect`
   - **Trigger:** `t18a_spawn_retries_on_executable_file_busy` only invokes the private helper `spawn_with_etxtbsy_retry` directly with synthetic closures; it never calls `HookPaths::run_hook*` / `run_command`.
   - **Effect:** If `run_command` (`git2-hooks/src/hookspath.rs:185-186`) dropped the `spawn_with_etxtbsy_retry` call and reverted to `command.spawn()?`, the test would still pass.

### Traced and verified clean
- `git2-hooks/src/error.rs` & `git2-hooks/src/lib.rs` (`CommitEditMsgFile::create`, `Drop`, `hooks_commit_msg`, `hooks_prepare_commit_msg` `OsStr` args, `PrePushRef::validate` / `try_to_stdin`, `hooks_pre_push`).
- `asyncgit/src/sync/config.rs` (`get_trusted_config_string` level order `Global -> XDG -> System -> ProgramData` excluding `Local`/`Worktree`/`App`, preserving `[includeIf "gitdir:..."]`; isolated-env tests for `get_global_config_string` and `get_trusted_config_string`).
- `asyncgit/src/sync/hooks.rs` (`validate_ref_name` in `get_remote_ref_for_push`, `pre_push_branch_update`, `pre_push_tag_updates`; verified `tags_missing_remote` returns full `refs/tags/...` names; checked `get_branch_upstream_merge` sibling in `asyncgit/src/sync/remotes/push.rs`).
- `src/popups/commit.rs` (`show_editor_with` pre-existing symlink refusal, `create_new` + `0o600`, `scopeguard::defer!` cleanup, `1 MiB` read cap).
- `src/popups/externaleditor.rs` (switch from `get_global_config_string` to `get_trusted_config_string`, removal of `--` terminator with `normalize_editor_target` `-`-prefix guard, `sanitize_path(None)` Unix fallback to `/usr/bin:/bin`, keeping `Some(".:relative")` empty).
- Static gates: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p git2-hooks` (38/38 passed), and all offline/sandbox-safe tests in `asyncgit` (208/208) and `gitui` (327/327) passed. No sensitive data introduced in any changed file.

### Not checked
- Compilation and runtime execution of `#[cfg(not(unix))]` (Windows) code paths in `src/popups/externaleditor.rs`, `src/popups/commit.rs`, `git2-hooks/src/lib.rs`, and `git2-hooks/src/hookspath.rs` (inspected statically only).
- Two pre-existing tests blocked by sandbox isolation: `asyncgit::sync::submodules::tests::test_smoke` (requires DNS/network to `github.com`) and `keys::key_config::tests::test_symbolic_links` (writes to `~/.config/gitui/`).
- Real-world concurrent `ETXTBSY` stress testing of hook execution under load.

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step compliance
- **STEP 18A (`TASK-0159`, `BUG-0102`):** Met all `Contract & Behavior` and `Must still work` items inside scope lock (`git2-hooks/src/hookspath.rs`). 5 consecutive `cargo test -p git2-hooks --locked` runs passed with zero `ETXTBSY` flakes.
- **STEP 18B (`TASK-0160`, `BUG-0020`, re-queued `17D`):** Met all `Contract & Behavior` and `Must still work` items inside scope lock (`git2-hooks/src/lib.rs`, `git2-hooks/src/error.rs`, `src/popups/commit.rs`).
- **STEP 18C (`TASK-0161`, `BUG-0023`, re-queued `17E`):** Met all `Contract & Behavior` and `Must still work` items inside scope lock (`git2-hooks/src/error.rs`, `git2-hooks/src/lib.rs`, `asyncgit/src/sync/hooks.rs`).
- **STEP 18D (`TASK-0162`, `BUG-0106`, `TASK-0158`):** Met all `Contract & Behavior` and `Must still work` items inside scope lock (`asyncgit/src/sync/config.rs`, `asyncgit/src/sync/mod.rs`).
- **STEP 18E (`TASK-0163`, `BUG-0103`, `BUG-0104`, `BUG-0105`, `BUG-0106`):** Scope lock respected (`src/popups/externaleditor.rs`). `get_trusted_config_string` wiring, `--` removal with `-`-prefix guard, and unset-`PATH` fallback are cleanly met. Shell-aware executable validation meets every explicit contract example, but `next_shell_word` misses POSIX shell operator delimiters, command substitution, and `PATH=` overrides (Independent Finding 1).

### Deferrals, amendments & deviations
- **Deferrals:** None in Phase 18 (re-queued `17D`/`17E` landed as `18B`/`18C`).
- **Amendments:** None.
- **Unrequested changes / validator misses:** No out-of-scope edits. Validator missed the `next_shell_word` shell-operator / command-substitution / `PATH=` bypass regression in STEP 18E.

### Origin mapping & filed items
| # | Independent finding | Class | Origin | Filed ID | Severity |
| :---: | :--- | :--- | :--- | :--- | :--- |
| 1 | `src/popups/externaleditor.rs:216-369` — `next_shell_word` ignores unquoted `;`/`&`/`\|`, `$(...)`/backticks, and `PATH=` overrides | `regression` | `coder` | `BUG-0107` | `medium` |
| 2 | `git2-hooks/src/lib.rs:89-99`, `src/popups/commit.rs:242-255` — `COMMIT_EDITMSG` read-back `symlink_metadata` + `File::open` TOCTOU | `new defect` | `plan` | `BUG-0108` | `low` |
| 3 | `git2-hooks/src/hookspath.rs:428-466` — `t18a` tests private retry helper only, not `HookPaths::run_hook*` wiring | `test defect` | `plan` | `TASK-0164` | `low` |

### Advances items ready to close (pending user approval)
- `BUG-0102` (STEP 18A), `BUG-0020` (STEP 18B), `BUG-0023` (STEP 18C), `BUG-0106` (STEP 18D/18E), `TASK-0158` (STEP 18D), `BUG-0103` (STEP 18E), `BUG-0104` (STEP 18E — original `~/` + `VAR=val` issue fixed; new tokenizer regression tracked separately as `BUG-0107`), `BUG-0105` (STEP 18E).

## Handoff
- **Verdict:** PASS WITH FINDINGS — all 5 steps (`18A`–`18E`) landed with zero deferrals/amendments; 1 medium tokenizer regression and 2 low follow-ups filed.
- **Pending items by priority:**
  - `medium`: `BUG-0107` (`git_tuit`) — reject unquoted shell operators (`;`, `&`, `|`), command substitutions (`$(...)`/backticks), and `PATH=` overrides in `src/popups/externaleditor.rs` `next_shell_word` / `extract_unix_editor_executable`.
  - `low`: `BUG-0108` (`git2_hooks`) — close `COMMIT_EDITMSG` read-back `symlink_metadata` + `File::open` TOCTOU window (requires `O_NOFOLLOW`/`O_NONBLOCK` if full Unix fix is desired).
  - `low`: `TASK-0164` (`git2_hooks`) — test `ETXTBSY` retry wiring through `HookPaths::run_hook` (real open-fd contention on Linux).
- **Deferred steps to re-split:** None.
- **User decisions:**
  1. Approve closing `BUG-0102`, `BUG-0020`, `BUG-0023`, `BUG-0103`, `BUG-0104`, `BUG-0105`, `BUG-0106`, and `TASK-0158` (with `BUG-0107` tracking the new `next_shell_word` regression).
  2. Decide whether to schedule `BUG-0107` (and optionally `TASK-0164`) in the next phase, and whether `BUG-0108` warrants adding `libc` or remains parked under the git-parity threat model.
