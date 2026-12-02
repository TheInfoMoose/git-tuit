# Phase 17 review

Range: `4513bc2817036af1d66db2cac96fe0b7502d1aba..c6266c66449d0c1206b71f64a0176a72de4f8fad`

## Independent pass

### Scope traced
Read full diffs and surrounding callers across all 6 changed code files:
- `asyncgit/src/sync/config.rs` & `asyncgit/src/sync/mod.rs`
- `asyncgit/src/sync/hooks.rs` & `git2-hooks/src/lib.rs`
- `src/args.rs`
- `src/popups/externaleditor.rs`

Ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p git2-hooks`, and offline unit tests in `gitui` and `asyncgit`. Checked sibling callers (`get_config_string`, `OpenExternalEditor`, `create_hook`, `chmod`, `which::`, `RepoPath::Workdir`, `Theme::init`) and verified `which::which_in("sh", Some(""), work_dir)` behavior against the compiled `which` crate.

### Findings

1. **`src/popups/externaleditor.rs:291` & `src/popups/externaleditor.rs:134` — Unconditional `--` argument passed before editor target path** (`regression`)
   - **Trigger**: Opening any file or `COMMIT_EDITMSG` when `GIT_EDITOR`, global `core.editor`, `VISUAL`, or `EDITOR` is a shell wrapper or `sh -c` snippet reading `$1` (the standard POSIX/Git editor interface, e.g. `sh -c 'myed "$1"' _`), or an editor that does not treat `--` as an option terminator (e.g. Windows `notepad.exe`/`wordpad`, Unix `joe`/`mg`).
   - **Effect**: Both Unix (`line 291`: `.arg("--").arg(path)`) and non-Unix (`line 134`: `args.push(OsStr::new("--"))`) unconditionally inject `"--"` as `$1` and shift the target path to `$2`. Wrapper scripts reading `$1` fail or write to a literal `--` file in `work_dir`, and non-POSIX editors attempt to open a file named `--`. In `open_file_in_editor`, `canonical_target` is already canonicalized via `std::fs::canonicalize` (always starts with `/` on Unix or `\\?\` on Windows, never `-`), so unconditional `--` adds no option-injection protection while breaking editors that worked at base.

2. **`src/popups/externaleditor.rs:407` — Existing `test_run_editor_quoted_command` test mutated from `$1` to `$2`** (`test defect`)
   - **Trigger**: Running `popups::externaleditor::tests::test_run_editor_quoted_command`.
   - **Effect**: The pre-existing regression test originally passed `"sh -c 'printf edited > \"$1\"' sh"` to verify the standard `$1` editor argument contract. The test was rewritten to `"$2"` to accommodate Finding 1 instead of preserving the base contract.

3. **`src/popups/externaleditor.rs:171-224` — `extract_editor_executable` / `validate_editor_executable` rejects valid `~/...` and `VAR=/path ...` Unix editor commands (and misparses env-prefixed commands)** (`regression`)
   - **Trigger**: Setting `GIT_EDITOR`, global `core.editor`, `VISUAL`, or `EDITOR` on Unix to a tilde path (e.g. `~/.local/bin/nvim`, `~/bin/editor`) or an env-prefixed command whose value contains `/` (e.g. `XDG_CONFIG_HOME=/home/user/.config nvim`, `VIMRUNTIME=/opt/vim vim`).
   - **Effect**: Both worked at base via `sh -c '{editor} "$@"'`. Now `extract_editor_executable` takes the first whitespace-delimited token and `validate_editor_executable` (lines 207-211) rejects it with `"editor executable must not be a relative path"` because `!Path::new(exe).is_absolute()` and it contains `'/'`. Conversely, because only the first token is inspected, an env-prefixed relative executable such as `FOO=1 ./fake_editor` passes validation and runs under `sh -c`.

4. **`src/popups/externaleditor.rs:226-234, 279-283` — Unset `PATH` breaks Unix editor launch even for absolute editor paths** (`regression`)
   - **Trigger**: Launching an external editor on Unix when `PATH` is unset (`None`), including when `GIT_EDITOR`/`EDITOR` is an absolute path (e.g. `/usr/bin/vim`).
   - **Effect**: At base, `Command::new("sh")` used OS `execvp` default path fallback (`/bin:/usr/bin`). Now `sanitize_path(None)` returns an empty `OsString`, causing `which::which_in("sh", Some(""), work_dir)` to fail with `"failed to locate sh in sanitized PATH"`.

5. **`asyncgit/src/sync/config.rs:120-125` & `src/popups/externaleditor.rs:69` — Global `includeIf "gitdir:..."` directives for `core.editor` no longer apply** (`regression`)
   - **Trigger**: User configures `core.editor` in `~/.gitconfig` inside a conditional `[includeIf "gitdir:..."]` block and relies on it without setting `GIT_EDITOR`.
   - **Effect**: At base, `get_config_string(repo, "core.editor")` read `repo.config()`, which evaluated global `includeIf "gitdir:..."` blocks. Now `get_global_config_string` uses `git2::Config::open_default()`, which has no repository context and ignores `gitdir:` conditional includes, falling through to `VISUAL`/`EDITOR`/`vi`.

6. **`src/args.rs:99-122` — `-t` / `--theme` rejects absolute paths and subdirectories under the config dir** (`regression`)
   - **Trigger**: Passing `--theme /path/to/custom.ron` or `--theme themes/amber.ron`.
   - **Effect**: At base, `confpath.join(arg_theme)` accepted absolute theme paths and nested subdirectories inside the config directory. Now `resolve_theme_path` rejects any input containing `/` or `\` or more than one `Component::Normal` (aligning with the existing CLI help string `"Set color theme filename loaded from config directory"`, but breaking any existing invocation passing a path or subdir).

7. **`asyncgit/src/sync/config.rs:185-226` — `get_global_config_string` is never tested returning `Some(...)`** (`test defect`)
   - **Trigger**: Running `sync::config::tests::t17a_*`.
   - **Effect**: `t17a_global_config_ignores_repo_local` only asserts `get_global_config_string` returns `None` for a repo-local key, while `t17a_config_reader_reads_standalone_config_file` calls private `get_config_string_from_config` directly. A stubbed `get_global_config_string` always returning `Ok(None)` would pass the entire test suite.

### Clean areas verified
- `git2-hooks/src/lib.rs` & `asyncgit/src/sync/hooks.rs`: `create_hook` returns `Result<PathBuf>` instead of panicking; `create_hook_in_path` replaces `Command::new("chmod")` with `OpenOptionsExt::mode(0o700)` + `file.set_permissions(Permissions::from_mode(0o700))` on the open fd; no remaining `chmod` subprocesses in `*.rs`; `t17c_create_hook_mode_0700_and_error_result` verifies new creation, tightening existing `0o644` file, and error propagation on missing directory.
- `src/popups/externaleditor.rs:236-269`: `resolve_contained_target` properly canonicalizes `work_dir`, `git_dir`, and target, requires a regular file, and blocks `..` and symlink escapes outside both roots; runs before `LeaveAlternateScreen`.
- `src/args.rs:124-169`: `resolve_repo_path` rejects empty/NUL `gitdir` and `workdir`, verifies `workdir` exists and is a directory, and canonicalizes `workdir`.
- No sensitive data (real IPs, hostnames, emails, tokens, internal paths) found in any changed files.

### Not checked
- Non-Unix (`#[cfg(not(unix))]` / Windows) compilation and runtime execution (inspected statically only).
- `asyncgit::sync::submodules::tests::test_smoke` (requires network access to `github.com`, blocked by sandbox) and `keys::key_config::tests::test_symbolic_links` (writes to `~/.config/gitui`, blocked by sandbox).
- Interactive PTY execution of `ExternalEditorPopup::open_file_in_editor` (alternate screen leave/re-enter).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract check
- **STEP 17A (`TASK-0152`, Advances `FEAT-0001`) — Met:** `get_global_config_string` added in `asyncgit/src/sync/config.rs`, backed by `git2::Config::open_default()`, sharing private helper `get_config_string_from_config`, re-exported in `asyncgit/src/sync/mod.rs`, with both named tests passing. Minor note: `get_config_string_from_config` propagates non-`NotFound` `get_entry` errors instead of mapping all `get_entry` errors to `Ok(None)`; valid keys are unaffected.
- **STEP 17B (`TASK-0153`, Advances `BUG-0025`, `BUG-0026`) — Met per spec, with plan-origin regressions:** Trusted editor selection, empty-value fallthrough, executable validation, sanitized `PATH`, `resolve_contained_target` before `LeaveAlternateScreen`, `--` terminator, and all 4 named tests match the contract. However, the contract itself caused Findings 1–4 (none withdrawn; see below).
- **STEP 17C (`TASK-0154`, Advances `BUG-0021`) — Met:** `create_hook` returns `Result<PathBuf>`, `chmod` subprocess and production `.unwrap()` calls removed, `0o700` applied via `OpenOptionsExt::mode` + `file.set_permissions`, workspace callers updated, and `t17c_create_hook_mode_0700_and_error_result` passes. Side effect: removing the `chmod` subprocess narrowed the write-to-exec window across parallel `git2-hooks` test threads, amplifying the pre-existing Linux `ETXTBSY` race (`BUG-0102`, previously seen once in STEP 16E) that blocked 17D and 17E.
- **STEP 17D (`TASK-0155`, Advances `BUG-0020`) — Deferred:** Saved in `.phased/deferred/17D.md` (`.git/phased/deferred/17D.patch`). Implementation passed validator (`agy-hydrogen-val`), then `phased:step_check` failed on `ETXTBSY` (`ExecutableFileBusy`) in `test_hooks_prep_commit_msg_reject`. Retrying `Command::spawn` in `git2-hooks/src/hookspath.rs` was outside `ALLOWED_FILES`; Neon filed `BUG-0102` and reported `Blocked`. `BUG-0020` remains unmet and `pending`.
- **STEP 17E (`TASK-0156`, Advances `BUG-0023`) — Deferred:** Saved in `.phased/deferred/17E.md` (`.git/phased/deferred/17E.patch`). Implementation passed validator, then `phased:step_check` hit the same `ETXTBSY` race (`BUG-0102`) in `test_hooks_commit_msg_with_shell_command_ok`. `BUG-0023` remains unmet and `pending`.
- **STEP 17F (`TASK-0157`, Advances `BUG-0030`, `BUG-0035`) — Met:** `resolve_theme_path` (validated before `create_dir_all`, preserving config-dir symlinks) and `resolve_repo_path` (`gitdir` empty/NUL check; `workdir` existence, `is_dir`, canonicalization) match the contract, with both named tests passing.

### Unrequested changes, amendments, and validator deviations
- **Unrequested changes:** None. Every modified code file is within completed steps' `ALLOWED_FILES`. (Working tree has pre-existing unstaged `M .phased/reviews/15.md` and untracked `docs/` from outside Phase 17.)
- **Amendments:** None (`.phased/amendments/` absent).
- **Validator deviations:** Scope checks held. Validator confirmed STEP 17B strictly against its contract without flagging the plan-origin regressions in Findings 1–4.

### Independent findings — origin and disposition
| # | Location | Class | Origin | Disposition |
| :-: | :--- | :--- | :--- | :--- |
| 1 | `src/popups/externaleditor.rs:291, 134` | `regression` | `plan` | Kept (plan explicitly mandated unconditional `--` and dropped `$1` wrappers, despite `canonical_target` already being absolute and non-dash); filed `BUG-0103` (`medium`). |
| 2 | `src/popups/externaleditor.rs:407` | `test defect` | `plan` | Kept (plan instructed rewriting `test_run_editor_quoted_command` from `$1` to `$2`); tracked in `BUG-0103`. |
| 3 | `src/popups/externaleditor.rs:171-224` | `regression` | `plan` | Kept (first-token separator check rejects `~/...` and `VAR=/path ...`, while passing `FOO=1 ./fake_editor`); filed `BUG-0104` (`medium`). |
| 4 | `src/popups/externaleditor.rs:226-234, 279-283` | `regression` | `plan` | Kept (fail-closed empty sanitized `PATH` breaks unset `PATH` even for absolute editor binaries); filed `BUG-0105` (`low`). |
| 5 | `asyncgit/src/sync/config.rs:120-125` | `regression` | `plan` | Kept (`Config::open_default()` lacks repo context for global `includeIf "gitdir:..."`); filed `BUG-0106` (`low`). |
| 6 | `src/args.rs:99-122` | `regression` | `plan` | Kept as documented deliberate `Drops` (core goal of `BUG-0030`, matches existing CLI help text); no bug filed. |
| 7 | `asyncgit/src/sync/config.rs:185-226` | `test defect` | `plan` | Kept (`get_global_config_string` only asserted returning `None`); filed `TASK-0158` (`low`). |

## Handoff

- **Verdict:** Partial pass (4/6 steps landed: 17A, 17B, 17C, 17F; 2 deferred: 17D, 17E due to `BUG-0102` `ETXTBSY` flake). No critical/high defects in landed code; 2 medium editor regressions (`BUG-0103`, `BUG-0104`) and 3 low follow-ups filed.
- **Blocker to fix first (before re-running 17D/17E):**
  - `BUG-0102` (`medium`, `git2_hooks`, already filed): retry `Command::spawn` on `ErrorKind::ExecutableFileBusy` in `git2-hooks/src/hookspath.rs` so parallel `git2-hooks` tests stop flaking.
- **Deferred steps to re-queue (after `BUG-0102`; contracts validated clean, no re-split needed):**
  - `STEP 17D` (`TASK-0155`, `BUG-0020` critical): Safe Atomic `COMMIT_EDITMSG` Handling.
  - `STEP 17E` (`TASK-0156`, `BUG-0023` high): Validate `pre-push` Hook Ref Names.
- **New pending items by priority:**
  - Medium: `BUG-0103` (drop unconditional `--` before canonical editor target / restore `test_run_editor_quoted_command` to `$1`), `BUG-0104` (fix `validate_editor_command` rejecting `~/...` and `VAR=/path ...` while allowing `FOO=1 ./evil`).
  - Low: `BUG-0105` (fallback system `PATH` when `PATH` is unset), `BUG-0106` (global `includeIf "gitdir:..."` for `core.editor`), `TASK-0158` (positive `Some(...)` test for `get_global_config_string`).
- **Ready to close on user approval (`Advances:`):** `FEAT-0001`, `BUG-0021`, `BUG-0025`, `BUG-0026`, `BUG-0030`, `BUG-0035` (`BUG-0020` and `BUG-0023` remain pending).
- **Decisions for user:**
  1. `BUG-0103`: Drop `--` for canonicalized editor paths (restoring `$1` wrappers and Windows `notepad.exe`), or keep `--` as an intentional `Drops`?
  2. `BUG-0106`: Support global `includeIf "gitdir:..."` for `core.editor`, or close won't-fix?
  3. Approve closing `FEAT-0001`, `BUG-0021`, `BUG-0025`, `BUG-0026`, `BUG-0030`, `BUG-0035` and committing the review + `.tracker/`?
