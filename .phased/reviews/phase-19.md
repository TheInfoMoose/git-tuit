# Phase 19 review

Range: `9263adb6c9fc9fb57dc093ec19315d589d63b3ba..2f4afbd928403fb664a72b7c7447902e4a50dca3`

## Independent pass

### F1 — `cargo deny check` (`bans`) fails on 7 duplicate crate versions introduced by `gix 0.91.0`
- **Location:** `asyncgit/Cargo.toml:23`, `git2-hooks/Cargo.toml:18`, `Cargo.lock`, `deny.toml:34-68`
- **Class:** `regression`
- **Trigger:** Run `cargo deny check` (required CI gate at `.github/workflows/ci.yml:130`).
- **Effect:** `cargo deny --offline check` exits with code 2 (`bans FAILED`) due to 7 `error[duplicate]` violations under `multiple-versions = "deny"` that did not exist at `9263adb`:
  1. `gix-path` (`0.12.2` via `git2-hooks/Cargo.toml:18` vs `0.14.2` via `gix 0.91.0`)
  2. `gix-trace` (`0.1.20` via `gix-path 0.12.2` vs `0.3.2` via `gix 0.91.0`)
  3. `gix-validate` (`0.11.2` via `gix-path 0.12.2` vs `0.13.2` via `gix 0.91.0`)
  4. `jiff` (`0.2.32` via `gitui`/`env_logger` vs `1.1.0` via `gix-date 0.19.0`)
  5. `lock_api` (`0.4.14` via `parking_lot 0.12.5`/`dashmap` vs `0.5.0` via `parking_lot 0.13.0`)
  6. `parking_lot` (`0.12.5` via `crossterm`/`prodash`/`serial_test` vs `0.13.0` via `gix-*`)
  7. `parking_lot_core` (`0.9.12` via `gitui`/`dashmap`/`parking_lot 0.12.5` vs `0.10.0` via `parking_lot 0.13.0`)
  Additionally, `deny.toml:23-31` retains 9 now-unmatched `advisories.ignore` entries (`RUSTSEC-2026-0574` through `RUSTSEC-2026-0582` for `heapless 0.8`), producing 9 `warning[advisory-not-detected]` warnings now that `faster-hex 2.1.0` dropped `heapless`.

### F2 — POSIX `\\\n` line continuation bypasses `PATH` override, command substitution, and relative-executable checks in `externaleditor.rs`
- **Location:** `src/popups/externaleditor.rs:230-257` (`consume_double_quoted`), `src/popups/externaleditor.rs:286-293, 326-331` (`next_shell_word`)
- **Class:** `new defect`
- **Trigger:** Pass an editor command containing a POSIX backslash-newline (`\\\n`) line continuation to `validate_editor_command` / `run_editor`:
  - `true "$\\\n(./fake_editor)"` (double-quoted `$` separated from `(` by `\\\n`)
  - `PA\\\nTH=. fake_editor` (unquoted `PATH=` split by `\\\n`)
  - `FO\\\nO=1 ./fake_editor` or `\\\nFOO=1 ./fake_editor` (unquoted prefix env assignment containing `\\\n` before a relative executable)
- **Effect:**
  - In `consume_double_quoted` (lines 238-253), when `qch == '$'`, `chars.peek()` sees `'\\'`, not `'('`; on the next iteration `'\\'` consumes `'\n'` and continues without tracking the pending `'$'`. `validate_editor_command` returns `Ok(())`, and `/bin/sh -c` strips the `\\\n` line continuation before expansion and executes `$(./fake_editor)` (verified live against `/bin/sh`).
  - In `next_shell_word` (lines 286-293), unquoted `\\\n` sets `saw_quote_or_escape = true` and pushes `'\n'` to `value`, preventing `env_var_name` recognition (lines 326-331). `extract_unix_editor_executable` then mistakes `PA\nTH=.` or `FO\nO=1` for the executable (no `/`, `..`, or `\0`, so `validate_editor_executable` returns `Ok(())`) and skips validating `fake_editor` / `./fake_editor`. `/bin/sh -c` strips `\\\n` before tokenizing, executing `PATH=. fake_editor` or `FOO=1 ./fake_editor` from `work_dir` (verified live against `/bin/sh`).

### F3 — `AsyncLog::fetch` does not invalidate `current_head` when `fetch_helper` fails, permanently suppressing retries until `HEAD` moves
- **Location:** `asyncgit/src/revlog.rs:171-192` (`AsyncLog::fetch`)
- **Class:** `new defect`
- **Trigger:** `AsyncLog::fetch()` sets `*self.current_head.lock()? = head.target().map(CommitId::new)` at lines 171-174 before spawning the rayon worker; `Self::fetch_helper(...)` then fails with `Err(e)` (e.g., transient IO/lock/repo error) inside the worker at lines 179-187.
- **Effect:** The worker logs the error, clears `pending`, and calls `Self::notify(&sender)`, but `current_head` remains pinned to the current `HEAD` OID. On the resulting `Revlog::update()` (and any subsequent refresh or tab re-entry calling `AsyncLog::fetch()`), `self.head_changed()?` compares `head.target()` against `current_head`, returns `Ok(false)`, and `fetch()` returns `Ok(FetchStatus::NoChange)` indefinitely until `HEAD` changes to a different commit. Compare sibling `asyncgit/src/status.rs:138`, which invalidates its cache generation after `fetch_helper`.
- **Related sibling note (old bug):** `asyncgit/src/revlog.rs:160-174` also leaves `self.pending` stuck at `true` if `self.clear()?`, `repo(&self.repo)?`, or `self.current_head.lock()?` returns `Err` prior to `rayon_core::spawn`. Additionally, `asyncgit/src/revlog.rs:252,295` ignores `notify` send errors inside the batch loop rather than stopping early when the receiver disconnects.

### F4 — Missing tests for `AsyncLog` non-panicking error paths
- **Location:** `asyncgit/src/revlog.rs:179-192, 319-323, 326-413`
- **Class:** `test defect`
- **Trigger:** Inspecting `asyncgit/src/revlog.rs` tests.
- **Effect:** No unit tests were added to verify that `AsyncLog::fetch()` survives a `fetch_helper` failure without panicking (clearing `pending` and remaining retryable) or that `AsyncLog::notify` handles a dropped receiver without panicking.

### F5 — Double `"gix error:"` display prefix in `asyncgit::Error::Gix`
- **Location:** `asyncgit/src/error.rs:11, 107-108`
- **Class:** `new defect`
- **Trigger:** Formatting any `asyncgit::Error::Gix(GixError::Gix(err))` via `Display` (`{e}`).
- **Effect:** `Error::Gix` uses `#[error("gix error:{0}")]` wrapping `GixError::Gix` which uses `#[error("gix error: {0}")]`, producing `"gix error:gix error: <inner>"`. (`GixError` is only used inside private `mod error` and not re-exported by `asyncgit/src/lib.rs:72`.)

### F6 — Stale MSRV `1.88` documentation after bump to `1.95`
- **Location:** `README.md:229`, `tombi.toml:5`
- **Class:** `new defect`
- **Trigger:** Reading build requirements in `README.md:229` or TOML formatting rationale in `tombi.toml:5`.
- **Effect:** `README.md:229` still states `Minimum supported rust/cargo version: 1.88` and `tombi.toml:5` still references `MSRV (rust 1.88)` even though all workspace `Cargo.toml`s, `.clippy.toml`, and `.github/workflows/ci.yml` were bumped to `1.95`.

### F7 — Remaining `.expect(...)` panics in sibling `asyncgit` background worker threads
- **Location:** `asyncgit/src/commit_files.rs:111-118`, `asyncgit/src/blame.rs:145`, `asyncgit/src/diff.rs:149`, `asyncgit/src/pull.rs:109-119`, `asyncgit/src/push.rs:120-130`, `asyncgit/src/push_tags.rs:105-113`, `asyncgit/src/remote_progress.rs:86-89`
- **Class:** `old bug`
- **Trigger:** A fetch error in `AsyncCommitFiles::fetch_helper` or a dropped notification channel receiver in any of these background workers.
- **Effect:** Panics the background worker thread (leaving `pending` permanently non-zero in `AsyncCommitFiles` on fetch error). Pre-existing at `9263adb`.

### What was checked
- Read full diff across all 14 changed code/config files (`9263adb..2f4afbd`), including full `Cargo.lock` diff.
- Traced `src/popups/externaleditor.rs` parser/validator/runner and verified `\\\n` bypasses live against `/bin/sh`.
- Traced `asyncgit/src/revlog.rs` state transitions and callers (`src/tabs/revlog.rs`, `src/popups/file_revlog.rs`) and grepped `asyncgit/src/` for sibling worker patterns.
- Traced all `gix` usages across the workspace, `asyncgit/src/error.rs`, and `asyncgit/src/sync/status.rs`.
- Ran `cargo fmt --all -- --check` (pass), `cargo clippy --workspace --all-targets -- -D warnings` (pass), `cargo deny --offline check` (failed on `bans` with 7 duplicate crate errors + 9 unmatched advisory warnings), and `cargo test --workspace --locked` (all tests passed except 2 sandbox-blocked tests).
- Checked changed files for sensitive data (none found; tests use placeholder `/home/testuser/.config`).

### What was NOT checked
- Compilation and tests under Rust MSRV `1.95` (not installed locally; host has `stable` and `1.99.1` only).
- `x86_64-unknown-linux-musl` target build/tests.
- `tombi format --check` (`tombi` binary not installed locally; visually verified TOML edits are single-line value bumps).
- Non-Unix (`#[cfg(not(unix))]`) compilation and editor execution paths.
- Online `cargo deny check advisories` against a freshly fetched advisory DB (offline cached DB used).
- The 2 sandbox-blocked tests: `asyncgit::sync::submodules::tests::test_smoke` (requires network to `github.com`) and `gitui::keys::key_config::tests::test_symbolic_links` (writes to read-only `~/.config/gitui`).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step contract evaluation

- **STEP 19A (`TASK-0165`, commit `737397ad` — landed, advances `BUG-0107`):**
  - All listed `Contract & Behavior`, `Must still work`, and `Tests` items (`t19a_rejects_shell_operators_command_subst_and_path_override`, `t19a_allows_single_quoted_operators_and_non_path_env`) are present and passing.
  - **Defect missed by tests (`F2`, origin: `coder`):** POSIX `\\\n` line continuation bypasses both `consume_double_quoted` (`$(...)` check) and `next_shell_word` (`PATH=` and relative-executable checks), allowing `./fake_editor` execution under `sh -c`.
- **STEP 19B (`TASK-0166`, commit `8fc1ef28` — landed, advances `BUG-0060` [already closed in STEP 3A `258d4080`]):**
  - Eliminated `heapless 0.8.0` from `Cargo.lock` by upgrading `gix` `0.84.0` -> `0.91.0` (`faster-hex` `2.1.0`) and bumped MSRV `1.88` -> `1.95` across all 7 workspace `Cargo.toml` files, `.clippy.toml`, and `.github/workflows/ci.yml` (`D43`).
  - **Regression (`F1`, origin: `plan` + `coder`):** `cargo deny check` (`bans`) now fails with 7 `error[duplicate]` violations. Three (`gix-path`, `gix-trace`, `gix-validate`) were avoidable inside `STEP 19B` because `git2-hooks/Cargo.toml` was in `ALLOWED_FILES` yet `gix-path = "0.12"` was left unbumped. Four (`jiff`, `lock_api`, `parking_lot`, `parking_lot_core`) plus 9 unmatched `heapless` advisory ignores stem from `STEP 19B` forbidding `deny.toml` edits (deferring them to `STEP 19D`, which then deferred) and omitting `cargo deny` from `STEP 19B`'s `POST_GATE`.
  - **Unrequested change & validator gap (`asyncgit/src/revlog.rs` — `F3`, `F4`, origin: `coder`):** After round 1 failed `phased:step_check` with `SIGABRT` in `gitui` tests, the coder modified `asyncgit/src/revlog.rs` (permitted by wildcard `ALLOWED_FILES: asyncgit/src/*.rs`) to log instead of `.expect(...)` in `AsyncLog::fetch` and `notify`. The validator (`round_05_stage_02_agy-hydrogen-val.toml`) approved the diff despite: (a) `revlog.rs` error-handling changes being unrequested by STEP 19B's contract (and overlapping pending `BUG-0075`), (b) `AsyncLog::fetch` failing to clear `current_head` on `fetch_helper` error (`F3`), and (c) zero tests for the new error paths (`F4`).
  - **Cosmetic error-display regression (`F5`, origin: `coder`):** Collapsing `GixError` produced `"gix error:gix error: <inner>"`.
  - **Plan-scope documentation drift (`F6`, origin: `plan`):** `README.md:229` and `tombi.toml:5` were outside `STEP 19B`'s `ALLOWED_FILES` and still cite MSRV `1.88`.
- **STEP 19C (`TASK-0167`, commit `f3b9ddb1` — DEFERRED):**
  - Blocked on `clippy::non_std_lazy_statics` at `src/components/utils/emoji.rs:4:24` (outside `ALLOWED_FILES`), filed as pending `TASK-0169`. Attempt saved locally at `.git/phased/deferred/19C.patch` (`arborium 2.18`, zero `bincode`).
  - **Re-staging note:** Fix `TASK-0169` (`emoji.rs` -> `std::sync::LazyLock`) before/with re-staged `19C`. Also note `.git/phased/deferred/19C.patch` added `arborium = { version = "2.18", features = [ ... ] }` as a multi-line inline table in `Cargo.toml`; when re-running `19C`, use a standard `[dependencies.arborium]` table or single-line inline table so `tombi format --check` stays green (`tombi.toml:4-6`).
- **STEP 19D (`TASK-0168`, commit `2f4afbd9` — DEFERRED):**
  - Never started (`PRE_GATE` failed because `bincode` remains in `Cargo.lock` after `19C` deferred). Must be re-staged after `19C` and `F1` (`git2-hooks` `gix-path` alignment).
- **Phase 19 Goal Status:** **PARTIAL / FAIL** — `heapless 0.8` is removed and `BUG-0107`'s listed cases are fixed, but `RUSTSEC-2025-0141` (`bincode` via `syntect`) remains, `deny.toml` ignores remain non-empty, `cargo deny check` is currently failing on `master` (`F1`), and `19A`/`19B` introduced `F2`–`F5`.

### Finding Origin Summary

| ID | Class | Origin | Summary |
| :--- | :--- | :--- | :--- |
| F1 | `regression` | `plan` + `coder` | `cargo deny check` (`bans`) fails on 7 duplicate crates (`gix-path/trace/validate` + `jiff`/`parking_lot*`/`lock_api`) + 9 stale `heapless` advisory ignores |
| F2 | `new defect` | `coder` | POSIX `\\\n` line continuation bypasses `PATH=`, double-quoted `$(...)`, and relative-executable checks in `externaleditor.rs` |
| F3 | `new defect` | `coder` | `AsyncLog::fetch` pins `current_head` before spawning and never clears it when `fetch_helper` fails, suppressing retries until `HEAD` moves |
| F4 | `test defect` | `coder` | No unit tests covering the new non-panicking `AsyncLog::fetch` / `notify` error paths in `asyncgit/src/revlog.rs` |
| F5 | `new defect` | `coder` | Duplicate `"gix error:gix error:"` display prefix in `asyncgit/src/error.rs` |
| F6 | `new defect` | `plan` | Stale MSRV `1.88` references in `README.md:229` and `tombi.toml:5` |
| F7 | `old bug` | `pre-existing` | Remaining `.expect(...)` panics in sibling `asyncgit` background workers (`commit_files.rs`, `blame.rs`, `diff.rs`, `pull.rs`, `push.rs`, `push_tags.rs`, `remote_progress.rs`) |

## Finding Triage Cards

### Card F1 — `cargo deny check` fails on 7 duplicate crates + 9 stale `heapless` ignores
- **Class:** `regression`
- **Origin:** `plan` + `coder`
- **Location:** `.rocket/components/git2_hooks.toml` (`git2-hooks/Cargo.toml:18`), `.rocket/components/git_tuit.toml` (`deny.toml:23-68`, `Cargo.lock`)
- **Impact:** Concrete CI failure — `.github/workflows/ci.yml:130` (`cargo deny check`) fails with exit code 2 (`bans FAILED`) on `master`.
- **Fix sketch:** Bump `git2-hooks/Cargo.toml` `gix-path` from `"0.12"` to `"0.14"` (eliminates `gix-path`, `gix-trace`, `gix-validate` duplicates); reconcile remaining `jiff`/`parking_lot`/`parking_lot_core`/`lock_api` duplicates and stale `heapless` ignores in `deny.toml` (with re-staged `STEP 19D`). Blast radius: `git2-hooks/Cargo.toml`, `Cargo.lock`, `deny.toml` (3 files).
- **Recommended disposition:** `[next-phase]` (`high`, scope `git2_hooks` or `git_tuit`) — restores broken CI `cargo deny check` gate; `TASK-0168` (`STEP 19D`) only covers `deny.toml`, not `git2-hooks/Cargo.toml`.

### Card F2 — POSIX `\\\n` line continuation bypasses Unix editor command validation
- **Class:** `new defect`
- **Origin:** `coder`
- **Location:** `.rocket/components/git_tuit.toml` (`src/popups/externaleditor.rs:230-257, 286-293, 326-331`)
- **Impact:** Concrete runtime security bypass (verified live against `/bin/sh`): `true "$\\\n(./fake_editor)"`, `PA\\\nTH=. fake_editor`, and `FO\\\nO=1 ./fake_editor` pass `validate_editor_command` and execute `./fake_editor` from `work_dir`.
- **Fix sketch:** Reject unquoted and double-quoted `\\\n` (or normalize POSIX line continuations before tokenizing/checking `$(` and `env_var_name`) in `next_shell_word` / `consume_double_quoted`, and add unit + `run_editor` regression tests. Blast radius: `src/popups/externaleditor.rs` (1 file).
- **Recommended disposition:** `[next-phase]` (`medium`, scope `git_tuit`) — closes direct bypass of STEP 19A's new security controls.

### Card F3 — `AsyncLog::fetch` does not reset `current_head` when `fetch_helper` fails
- **Class:** `new defect`
- **Origin:** `coder`
- **Location:** `.rocket/components/asyncgit.toml` (`asyncgit/src/revlog.rs:171-192`)
- **Impact:** Concrete runtime bug: after a transient `fetch_helper` error, `current_head` stays pinned to `HEAD`, so subsequent `AsyncLog::fetch()` calls return `FetchStatus::NoChange` and leave the Log tab empty/truncated until `HEAD` moves. (Related to pending `BUG-0075`.)
- **Fix sketch:** Clone `arc_current_head = Arc::clone(&self.current_head)` into the worker and clear `*head = None` on `Err(e)` (and reset `pending` if pre-spawn setup fails); add unit tests (covering F4). Blast radius: `asyncgit/src/revlog.rs` (1 file).
- **Recommended disposition:** `[next-phase]` (`medium`, scope `asyncgit`) — fixes state-corruption defect introduced by STEP 19B's unrequested `revlog.rs` edit.

### Card F4 — Missing tests for `AsyncLog` non-panicking error paths
- **Class:** `test defect`
- **Origin:** `coder`
- **Location:** `.rocket/components/asyncgit.toml` (`asyncgit/src/revlog.rs:179-192, 319-323, 326-413`)
- **Impact:** `synthetic/test-only` — error recovery in `AsyncLog::fetch` and `notify` has zero regression coverage.
- **Fix sketch:** Add unit tests in `asyncgit/src/revlog.rs` exercising `fetch` on a failing repo (asserting non-panic, `pending == false`, retryable `current_head` reset) and `notify` on a closed channel. Blast radius: `asyncgit/src/revlog.rs` (1 file).
- **Recommended disposition:** `[drop]` (fold test requirement into `F3` / `BUG-0075` rather than filing a separate tracker item), OR `[next-phase]` if operator prefers separate tracking.

### Card F5 — Duplicate `"gix error:gix error:"` display prefix in `asyncgit::Error::Gix`
- **Class:** `new defect`
- **Origin:** `coder`
- **Location:** `.rocket/components/asyncgit.toml` (`asyncgit/src/error.rs:11, 107-108`)
- **Impact:** Minor cosmetic error-message duplication (`"gix error:gix error: <msg>"`) when formatting `Error::Gix`.
- **Fix sketch:** Change `GixError::Gix` display attribute to `#[error("{0}")]` (or inline `gix::Error` into `Error::Gix` since `GixError` is private to `asyncgit`). Blast radius: `asyncgit/src/error.rs` (1 file).
- **Recommended disposition:** `[backlog]` (`low`, scope `asyncgit`) — low-impact cosmetic issue; avoid bloating next phase.

### Card F6 — Stale MSRV `1.88` references in `README.md` and `tombi.toml`
- **Class:** `new defect`
- **Origin:** `plan`
- **Location:** `.rocket/components/git_tuit.toml` (`README.md:229`, `tombi.toml:5`)
- **Impact:** Documentation drift — contributors reading `README.md` see MSRV `1.88` instead of `1.95`.
- **Fix sketch:** Update `1.88` -> `1.95` in `README.md:229` and `tombi.toml:5`. Blast radius: `README.md`, `tombi.toml` (2 files).
- **Recommended disposition:** `[backlog]` (`low`, scope `git_tuit`) — non-blocking doc cleanup.

### Card F7 — Remaining `.expect(...)` panics in sibling `asyncgit` worker threads
- **Class:** `old bug`
- **Origin:** `pre-existing`
- **Location:** `.rocket/components/asyncgit.toml` (`asyncgit/src/commit_files.rs:111-118`, `blame.rs:145`, `diff.rs:149`, `pull.rs:109-119`, `push.rs:120-130`, `push_tags.rs:105-113`, `remote_progress.rs:86-89`)
- **Impact:** Concrete runtime crash risk (pre-existing): a fetch failure in `AsyncCommitFiles` or a disconnected notification channel in these workers triggers `gitui`'s fatal panic hook.
- **Fix sketch:** Replace `.expect(...)` in worker closures with `log::error!(...)` and ensure `pending` counters decrement on error. Blast radius: 7 files in `asyncgit/src/`.
- **Recommended disposition:** `[backlog]` (`medium`, scope `asyncgit`) — pre-existing tech debt outside Phase 19's supply-chain scope.

## Handoff

- **Verdict:** PARTIAL / FAIL (2/4 steps landed: `19A`, `19B`; 2 deferred: `19C`, `19D`). `heapless 0.8` removed and `BUG-0107` closed (`737397ad`), but `bincode` (`RUSTSEC-2025-0141`) remains and `cargo deny check` (`bans`) currently fails on `master`.
- **Next-phase items (`pre_production`, pending):**
  - `BUG-0109` (`high`, `git2_hooks`): Bump `git2-hooks/Cargo.toml` `gix-path` `"0.12"` → `"0.14"` and reconcile remaining `jiff`/`parking_lot`/`parking_lot_core`/`lock_api` duplicates & stale `heapless` ignores in `deny.toml` (coordinate with re-staged `19D`).
  - `BUG-0110` (`medium`, `git_tuit`): Reject/normalize POSIX `\\\n` line continuations in `src/popups/externaleditor.rs` (`consume_double_quoted` & `next_shell_word`) + `run_editor` tests.
  - `BUG-0111` (`medium`, `asyncgit`): Clear `AsyncLog::current_head` on `fetch_helper` error (and guard pre-spawn `pending`) in `asyncgit/src/revlog.rs` + add error-path and closed-channel `notify` unit tests.
- **Backlog items (`backlog`, pending):**
  - `BUG-0112` (`medium`, `asyncgit`): Replace remaining `.expect(...)` panics in sibling `asyncgit` background workers.
  - `BUG-0113` (`low`, `asyncgit`): Remove duplicate `"gix error:gix error:"` display prefix in `asyncgit/src/error.rs`.
  - `TASK-0170` (`low`, `git_tuit`): Update stale MSRV `1.88` references in `README.md:229` and `tombi.toml:5` to `1.95`.
- **Deferred steps to re-stage:**
  - `TASK-0169` (`high`, `git_tuit`): Migrate `src/components/utils/emoji.rs` from `once_cell::sync::Lazy` to `std::sync::LazyLock` (unblocks `19C` `clippy::non_std_lazy_statics`).
  - `STEP 19C` (`TASK-0167`): Re-stage `syntect`/`two-face` replacement (`.git/phased/deferred/19C.patch` used `arborium 2.18` with zero `bincode`; avoid multi-line inline table in `Cargo.toml` so `tombi format --check` stays green).
  - `STEP 19D` (`TASK-0168`): Re-stage `deny.toml` `ignore = []` + `[bans].skip-tree` reconciliation after `BUG-0109` and `19C`.
- **Decisions for user:** Confirm whether `gitui` direct deps (`jiff`, `parking_lot_core`) should be bumped or skipped in `deny.toml` alongside `BUG-0109`/`19D`.
