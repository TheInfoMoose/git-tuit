# `git-tuit` Stepped Implementation Plan

**Goal:** make this `gitui` fork reliable on Linux CI/CD first, resolve all remaining application and supply-chain security findings, finish Linux usability and full Nebulous/Orrery amber CRT styling with role-based customizability, and then expand CI/CD and release support to macOS (`aarch64` + `x86_64`) and Windows (`x86_64-pc-windows-msvc`) once the Linux app is signed off. Keep the `gitui` binary name and `~/.config/gitui/` compatibility throughout.

**Audit reference:** [`AUDIT_REPORT.md`](AUDIT_REPORT.md). Every finding (`P0-01` … `P3-08`) has a pending neb item; `.phased/finding-items.json` maps finding ID → neb ID.

## Locked Decisions

- **Platform & CI staging:** Linux-first (`ubuntu-latest`: `stable` + MSRV `1.88`, `x86_64-unknown-linux-musl`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `tombi format --check` excluding `.tracker/**` and `.orrery/**`, `cargo deny check`) until Linux security, usability, and full theming are signed off; then add macOS (`aarch64-apple-darwin`, `x86_64-apple-darwin`) and Windows (`x86_64-pc-windows-msvc`) CI and release builds in the final phase. Upstream-only workflows (`nightly.yml`, `brew.yml`, `FUNDING.yml`, `stale.yml`) stay removed.
- **`chrono` advisory (`RUSTSEC-2026-0543`):** migrate the `chrono` usage sites to `jiff` (`0.2.32`, already in `Cargo.lock`). No `deny.toml` ignore.
- **Security & zero advisory ignores (supersedes Phase 4 git-parity exemption and BUG-0060 exception):** unpark and fix all remaining `P1`/`P2` audit security items (`BUG-0020`, `BUG-0021`, `BUG-0023`, `BUG-0025` + `FEAT-0001`, `BUG-0026`, `BUG-0030`, `BUG-0035`) AND eliminate all remaining `deny.toml` advisory ignores (`RUSTSEC-2025-0141` `bincode` via `syntect`, `RUSTSEC-2026-0574..0582` `heapless` via `faster-hex`), upgrading or replacing dependencies as needed so `[advisories].ignore` is empty.
- **Compatibility:** keep crate/binary name `gitui`, `~/.config/gitui/` configuration, keybindings and `theme.ron` override compatibility (without rewriting `theme.ron` on disk).
- **Styling & customizability (from the Nebulous and Orrery TUIs):**
  - 7-color P3 phosphor amber-on-black base: `BG_BLACK` (`#000000`), `PANEL_BG` (`#0C0800`), `AMBER_PRIMARY` (`#FFB000`), `AMBER_BRIGHT` (`#FFD866`), `AMBER_DIM` (`#996300`), `AMBER_DARK` (`#5C3A00`), `AMBER_ALERT` (`#FF5500`).
  - **BorderType:** `BorderType::Plain` (`Borders::ALL`, `┌─┐│└─┘`) with padded `" {title} "` titles.
  - **Diff/status accents:** warm phosphor-green additions (`#7FD962`) + `AMBER_ALERT` (`#FF5500`) deletions.
  - **Canvas background:** full-frame `BG_BLACK` (`#000000`), with `PANEL_BG` (`#0C0800`) repainted across modal popups and zero `Color::Reset` holes.
  - **Selection background:** lifted dark amber (`#2A1A00` / `Color::Rgb(42, 26, 0)`).
  - **Customizability:** single lenient `theme.ron` parser accepting mixed `Some(x)`/bare values and semantic role keys (with explicit per-field keys winning); never rewrite `theme.ron` (`save_patch` dropped) and show no UI nag banner for base-less files.
- **Formatting rules:** `rustfmt.toml` (`max_width = 70`, `hard_tabs = true`, `newline_style = "Unix"`), `.clippy.toml` (`msrv = "1.88.0"`), `tombi.toml` (`line-width = 220`, excluding `.tracker/**` and `.orrery/**`).

---

## Step Execution Roadmap

**Workflow:** phased

**Base gate:** `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked`

**Forbidden paths:** `AUDIT_REPORT.md:CLAUDE.md:.orrery/*:scripts/*:wix/*:docs/*`

**Planning files:** `AUDIT_REPORT.md`

**Base gate note:** Phases 2–3 ran on a weaker gate (fmt + build) while HEAD couldn't pass clippy. Phase 3 made the full gate green (STEP 3M, 6c7855d3), so from Phase 4 on every POST_GATE starts with fmt + `clippy --workspace --all-targets -D warnings` + `cargo test --workspace --locked`.

**Gate environment:** POST_GATE runs twice: in the agent container (Neon/Hydrogen) and on the host (`phased:step_check`, authoritative). The container has no PyYAML, so YAML parse checks are written as `{ ! python3 -c 'import yaml' 2>/dev/null || <parse>; }`: skipped in the container, enforced on the host. The toolchain is pinned in `rust-toolchain.toml` (STEP 2J) so `cargo fmt` gives the same result in both places.

**How to read this:** work goes strictly top to bottom through **Up Next**, one step at a time. The **#** column is the only order. Step IDs are kept because commits and notes cite them. A step whose "Waits on" names an Open Question or a **[USER]** action doesn't start until that's resolved.

**Who runs what (phased workflow, through Orrery `gemini-phased`):**
- **Planning & review (fresh `Neon High` [`gemini-4-neon-high`] baseline sessions; `Carbon` flagged only for complex steps, architectural escalations, or `--profile high-assurance`):** `project-plan` maintains the roadmap; `phase-plan` writes one phase as contract steps (behavior, interfaces, invariants, and test outcomes — never pre-written function bodies); `phase-review` runs an independent blind code-first review in a fresh session after the phase finishes. Stopped or deferred steps are triaged in a fresh `Neon High` `phase-issue` session.
- **Execution (Orrery `gemini-phased`):** **Gemini Hydrogen** (`agy-hydrogen-orch`, stage 0) performs mechanical intra-phase dispatch; **Gemini Neon** (`agy-neon-impl`, stage 1, `Neon Medium` for `/goal`, escalating via `--high` to `Neon High` on `/boost` or Strike-1 retry) executes each step; **Hydrogen** (`agy-hydrogen-val`, stage 2) performs mechanical checklist validation on the diff. Orrery's `phased:step_start` hook runs `PRE_GATE`, `neb start`, and the snapshot; the `phased:step_check` gate runs `scripts/phased-step.sh check`; `phased:step_commit` commits on pass; `phased:step_defer` saves the attempt and restores the tree on deferral. Nothing failing is committed.
- **Neon** never commits, never edits this file, and never edits the forbidden paths. It files bugs and scope lapses as **pending** neb items.
- **Two failures** on one step → the step is deferred. A step whose `PRE_GATE` then fails is deferred without running. Too many deferrals (`max(2, ⌈steps/3⌉)`) stop the phase early.

**Phase goal (Phase 21):** resolve Phase 20's `SyntaxText` review regressions (`theme.foreground` base styling, nested span layering, `O(M log M)` line sweep, and non-default/nested theme tests) and replace the split `theme.ron` parser and `save_patch` rewriter with a single lenient per-field parser supporting mixed `Some(x)`/bare values, 10 semantic role keys with explicit per-field override precedence, and updated `THEMES.md` documentation.

**Phase 21 format:** contract steps (outcome steps v2 with the TASK-0091 rule and a Tests list per step). Takes Phase 20 review `[next-phase]` findings `F1`+`F2`+`F4` (`src/ui/syntax_text.rs`) in `STEP 21A`, then unified lenient per-field `theme.ron` loading + `save_patch` removal (`BUG-0101`, `D33`) in `STEP 21B`, semantic role keys and override precedence (`D32`, `D47`) in `STEP 21C`, and `THEMES.md` role/precedence documentation (`TASK-0140`) in `STEP 21D`. `FEAT-0003` helpers (`commandbar_key`, `commandbar_splitter`, `section_header`, `info_title`) wait for Phase 22 (`D48`).

**Phase 21 decisions (user, 2026-12-04):**
- **D47 Semantic role key mapping (`D32`, resolving Q2):** 10 optional role keys (`canvas`, `panel`, `primary`, `bright`, `dim`, `rule`, `alert`, `add`, `delete`, `selection`) each accept `Some(Color)` or bare `Color` and apply after the base (`amber`/`classic`) and before explicit per-field overrides: `canvas` -> `canvas_bg`; `panel` -> `panel_bg`, `cmdbar_bg`; `primary` -> `command_fg`, `diff_file_modified`, `commit_author`, `branch_fg`, `border_focused_fg`; `bright` -> `selected_tab`, `selection_fg`, `diff_file_moved`, `commit_hash`, `push_gauge_fg`, `tag_fg`, `block_title_focused`, `scroll_thumb_fg`; `dim` -> `disabled_fg`, `commit_time`; `rule` -> `push_gauge_bg`, `scroll_track_fg`, `rule_fg`; `alert` -> `danger_fg`, `attention_fg`; `add` -> `diff_line_add`, `diff_file_added`; `delete` -> `diff_line_delete`, `diff_file_removed`; `selection` -> `selection_bg`. `use_selection_fg`, `line_break`, and `syntax` remain per-field only.
- **D48 `FEAT-0003` helpers:** defer `commandbar_key`, `commandbar_splitter`, `section_header`, and `info_title` to Phase 22 where their production callers (`FEAT-0005`, `TASK-0008`, `TASK-0009`) land, avoiding `#[allow(dead_code)]` under `#![deny(dead_code)]` (`src/main.rs:39`).
- **D49 Phase 20 review triage:** combine `[next-phase]` findings `F1`, `F2`, and `F4` (`src/ui/syntax_text.rs`) as `STEP 21A`; keep `F5`–`F7` in `backlog` and `F3` dropped (`D42`).

_Phase 20 goal (done, reviewed 2026-12-03; 20A–20D landed; F1, F2, F4 in 21A; F5, F6, F7 in backlog; F3 dropped):_ finish Phase 19's supply-chain remediation (`TASK-0167`, `TASK-0168`, `TASK-0169`, `BUG-0109`) so `bincode`, `syntect`, `two-face`, and direct `once_cell`/`parking_lot_core` are removed and `cargo deny --offline check` passes with `[advisories].ignore = []`, and close both Phase 19 review defects (`BUG-0110` POSIX `\\\n` editor bypass and `BUG-0111` `AsyncLog::current_head` error reset + tests).

**Phase 20 format:** contract steps (outcome steps v2 with the TASK-0091 rule and a Tests list per step). Takes re-staged `19C` (`TASK-0167`) + `TASK-0169` (`emoji.rs` `std::sync::LazyLock` unblocker) first so workspace `clippy` is green, then `BUG-0109` + re-staged `19D` (`TASK-0168`) to align `git2-hooks` `gix-path` `"0.14"` and empty `deny.toml` advisory ignores, then `BUG-0110` (`externaleditor.rs` `\\\n` hardening) and `BUG-0111` (`asyncgit/src/revlog.rs` error-path state reset and tests). Low/pre-existing Phase 19 review items (`BUG-0112`, `BUG-0113`, `TASK-0170`) remain parked in `backlog`.

**Phase 20 decisions (pending approval, 2026-12-03):**
- **D45 Direct deps & `deny.toml` (`BUG-0109`, `TASK-0168`):** bump `git2-hooks/Cargo.toml` `gix-path` `"0.12"` → `"0.14"` (eliminates `gix-path`, `gix-trace`, `gix-validate` duplicates); remove unused `parking_lot_core = "0.9"` from root `Cargo.toml`; keep `jiff = "0.2"` in root `Cargo.toml` (dev-dep `env_logger 0.11.9` pins `jiff 0.2.32` regardless, and `jiff 1.1` renames `Zoned` → `ZonedDateTime` across 5 files) and skip upstream transitive duplicates (`jiff`, `parking_lot`, `parking_lot_core`, `lock_api`) in `deny.toml` `[bans].skip-tree`.
- **D46 Phase 19 completion order (`TASK-0169` + `TASK-0167`):** combine `src/components/utils/emoji.rs` `std::sync::LazyLock` migration (`TASK-0169`) with the `bincode`-free syntax highlighter swap (`TASK-0167`) in `STEP 20A` (and drop direct `once_cell` from `Cargo.toml`) so `clippy::non_std_lazy_statics` under `msrv = "1.95.0"` is resolved before any subsequent step edits `gitui` or workspace crates.

_Phase 19 goal (partial pass, reviewed 2026-12-03; 19A and 19B landed, 19C and 19D deferred and re-queued as 20A and 20B; review findings `BUG-0109`–`BUG-0111` in Phase 20, `BUG-0112`/`BUG-0113`/`TASK-0170` parked in `backlog`):_ harden the Unix external editor tokenizer against shell operators, command substitution, and `PATH=` overrides (`BUG-0107`) and eliminate all remaining RustSec advisory ignores (`RUSTSEC-2026-0574..0582` `heapless 0.8` and `RUSTSEC-2025-0141` `bincode 1.x`) from `Cargo.lock` and `deny.toml` so `cargo deny --offline check` passes with `ignore = []`.

**Phase 19 format:** contract steps (outcome steps v2 with the TASK-0091 rule and a Tests list per step). Takes `BUG-0107` (Phase 18 review medium security regression in `src/popups/externaleditor.rs`), `BUG-0060` (`heapless 0.8` removal via `gix`/`faster-hex` upgrade, bumping workspace MSRV if required), `RUSTSEC-2025-0141` (replacing `syntect` and `two-face` with a `bincode`-free syntax highlighter), and emptying `deny.toml` `[advisories].ignore = []`. `TASK-0164` and `BUG-0108` stay parked.

**Phase 19 decisions (user, 2026-12-02):**
- **D42 Highlighter replacement (`RUSTSEC-2025-0141`):** swap syntax highlighting off `syntect` and `two-face` to a `bincode`-free Rust syntax highlighter (e.g., `tree-sitter`-based such as `lumis` or `arborium`) while preserving the `SyntaxText`/`AsyncSyntaxJob` interface and graceful fallback to `DEFAULT_SYNTAX_THEME`; drops `.tmTheme` custom theme loading and `syntect`-specific `regex-fancy`/`regex-onig` features.
- **D43 `heapless 0.8` and MSRV (`BUG-0060`):** upgrade `gix` / `faster-hex` to eliminate `heapless 0.8.0` from `Cargo.lock`, bumping MSRV across workspace `Cargo.toml`s, `.clippy.toml`, and `.github/workflows/ci.yml` if upstream requires `>1.88`.
- **D44 Phase 18 handoff triage:** include `BUG-0107` (medium security regression) as `STEP 19A`; keep `TASK-0164` and `BUG-0108` parked.

_Phase 18 goal (done, reviewed 2026-12-02; follow-up `BUG-0107` in `19A`, `TASK-0164` and `BUG-0108` parked):_ finish the blocked Phase 17 application security hardening (`BUG-0102` hook spawn `ETXTBSY` retry, re-queued `BUG-0020` safe atomic `COMMIT_EDITMSG`, and re-queued `BUG-0023` `pre-push` ref validation) and resolve all Phase 17 review follow-ups (`BUG-0103`–`BUG-0106`, `TASK-0158`) so external editors, global `includeIf "gitdir:..."` config, and git hooks are hardened without regressing valid POSIX/non-POSIX editor workflows.

**Phase 18 format:** contract steps (outcome steps v2 with the TASK-0091 rule and a Tests list per step). Takes `BUG-0102` (bounded `ExecutableFileBusy` retry on hook spawn), re-queued `17D` -> `18B` (`BUG-0020`), re-queued `17E` -> `18C` (`BUG-0023`), `BUG-0106` + `TASK-0158` (repo-aware trusted config preserving global `includeIf "gitdir:..."` + positive global config test), and `BUG-0103` + `BUG-0104` + `BUG-0105` (drop unconditional `--` for canonical paths restoring `$1`, fix `~/` and `VAR=val` editor command validation, fallback system `PATH` when `PATH` is unset, and wire repo-aware trusted config into `ExternalEditorPopup`).

**Phase 18 decisions (user, 2026-12-02):**
- **D39 Scope:** finish blocked Phase 17 security items (`BUG-0102`, `BUG-0020`, `BUG-0023`) and all Phase 17 review follow-ups (`BUG-0103`–`BUG-0106`, `TASK-0158`) before starting supply-chain remediation (shifted to Phase 19).
- **D40 Editor target argument (`BUG-0103`):** drop unconditional `--` before canonicalized target paths so standard POSIX `$1` editor wrappers and non-POSIX editors (`notepad.exe`, `joe`, `mg`) work; guard only relative dash-prefixed paths with `./` without shifting `$1`.
- **D41 Global `includeIf` (`BUG-0106`):** add repo-aware `get_trusted_config_string(repo_path, key)` preserving global/XDG/system `[includeIf "gitdir:..."]` directives while strictly ignoring `Local`/`Worktree`/`App` config, and wire `ExternalEditorPopup` to it.

_Phase 17 goal (partial pass, reviewed 2026-12-02; 17D and 17E deferred on `BUG-0102` and re-queued as 18B and 18C):_ close every parked `P1`/`P2` application security finding across `gitui`, `asyncgit`, and `git2-hooks` (`FEAT-0001`, `BUG-0025`, `BUG-0026`, `BUG-0021`, `BUG-0020`, `BUG-0023`, `BUG-0030`, `BUG-0035`) so untrusted repositories, symlinks, hook refspecs, and CLI arguments cannot execute repo-local editors, escape containment, create insecure temp files, or inject flags/refs.

**Phase 17 format:** contract steps (outcome steps v2 with the TASK-0091 rule and a Tests list per step). Takes `FEAT-0001` (trusted global-only git config reader), `BUG-0025` + `BUG-0026` (external editor launch hardening, target containment, `--` option terminator), `BUG-0021` (`create_hook` `0o700` without `chmod` or `.unwrap()`), `BUG-0020` (atomic `0o600` non-symlink bounded `COMMIT_EDITMSG` with RAII cleanup and `OsStr` hook args), `BUG-0023` (`pre-push` ref name validation), and `BUG-0030` + `BUG-0035` (`--theme`, `-d`, and `-w` CLI path validation).

_Phase 16 goal (done, reviewed 2026-12-01):_ every Linux CI and release gate (`stable`, MSRV `1.88`, `x86_64-unknown-linux-musl`, `rustfmt`, `tombi`, `cargo-deny`) runs green deterministically without tracker-file lint failures, flaky test retries, lockfile advisory failures, or upstream GitHub leftovers.

**Phase 16 format:** contract steps (outcome steps v2 with the TASK-0091 rule and a Tests list per step). Takes `BUG-0076` (flaky `t7j_focus_leaves_only_loaded_empty_diff` async diff race), `tombi.toml` `.tracker/**`/`.orrery/**` exclusions, the `RUSTSEC-2026-0592` (`url` `2.5.4` -> `2.5.9`) lockfile fix blocking `cargo deny check`, Linux `ci.yml`/`cd.yml`/`Makefile` parity, and removal of upstream `.github/{FUNDING,stale}.yml`.

_Phase 15 goal (done, reviewed 2026-11-24):_ a `theme.ron` that sets `base` keeps its colors whether or not they're wrapped in `Some`; the base-less notice is proven by a test; the changelog describes the amber default; the frame is painted with the theme canvas color, the tab bar uses the amber chrome, and the spinner is themed.

**Phase 15 format:** outcome steps v2 with the TASK-0091 rule and a Tests list per step. Takes the Phase 14 review findings BUG-0098, TASK-0140, BUG-0099 and the first chrome item FEAT-0004 (P3-04, frame paint, tab bar, spinner). The rest of the chrome stays in the Phase 16 outline.

**Phase 15 decisions (user, 2026-11-24):**
- **D27 Scope:** the three Phase 14 follow-ups plus frame paint, tab bar and spinner.
- **D28 Mixed-form base:** a file that sets `base` and writes its colors without `Some` gets those colors on the named base, and is never rewritten (BUG-0098).
- **D29 Base-less notice:** stays log-only; the decision to log it is made testable (TASK-0140).
- **D30 Tab chrome:** the active tab is BOLD and UNDERLINED in both themes. A new `rule_fg` field colors the tab dividers and the rule under the tab bar: amber `#5C3A00`; on the classic base an unset `rule_fg` follows `disabled_fg`, so classic looks unchanged.

**Phase 14 goal (done):** a `theme.ron` that names a base is never rewritten; `base` is read case-insensitively, with or without `Some`; a theme file without a base says in the log how to get amber; THEMES.md and the changelog say the same.

**Phase 14 format:** outcome steps v2 with the TASK-0091 rule and a Tests list per step. Takes the Phase 13 review findings BUG-0095, BUG-0097, BUG-0096 and TASK-0137. The chrome migrations move to the Phase 15 outline.

**Phase 14 decisions (user, 2026-11-24):**
- **D24 Scope:** the theme base fixes only; chrome stays in the outline.
- **D25 Bare base:** `base: "amber"` (no `Some`) means the same as `base: Some("amber")`. Base names match trimmed and ASCII case-insensitively.
- **D26 Base-less notice:** a theme file without a base logs one info line naming `base: Some("amber")`, and CHANGELOG Unreleased says base-less files now fill from classic.

_Phase 13 goal (done, reviewed 2026-11-24):_ existing `theme.ron` files render as they did before the amber default; with no theme file, amber is the default only on truecolor terminals and the classic gitui colors everywhere else; the scrollbar thumb is visible against its track; theme tests compare every field.

**Phase 13 format:** outcome steps v2 with the TASK-0091 rule and a Tests list per step. Takes the Phase 12 review findings BUG-0092, BUG-0093, BUG-0094 and TASK-0130. The chrome migrations (TASK-0008, TASK-0009, FEAT-0004, FEAT-0005, TASK-0010) move to the Phase 14 outline. "Classic" means the launch `Theme::default()` at `389ae89b` (the Phase 12 base), read with `git show 389ae89b:src/ui/style.rs`.

**Phase 13 decisions (user, 2026-11-23):**
- **D21 Default:** with no theme file, amber when `COLORTERM` is `truecolor` or `24bit`; the classic colors otherwise. Light-background truecolor terminals still get amber; THEMES.md says how to switch.
- **D22 Existing files:** a `theme.ron` that exists resolves against the classic colors unless it says `base: Some("amber")`. Nothing writes to the user's file except the existing old-format conversion.
- **D23 Thumb:** a new `scroll_thumb_fg` field. Amber default `#FFD866`; classic default is the classic `selection_bg`.

_Phase 12 goal (done, reviewed 2026-11-23):_ the default theme is the amber CRT palette with `theme.ron` overrides and old theme files still loading; focused borders, scrollbar tracks, attention blocks and the shared list/dialog/popup blocks take their colors from the theme with plain borders and padded titles; the discard confirmation is tested through the app's own dispatch.

**Phase 12 format:** outcome steps v2 with the TASK-0091 rule and a Tests list per step. Takes theme part 1 (P3-01 FEAT-0002, P3-02 FEAT-0003 in part, P3-03 TASK-0007) and the Phase 11 review follow-up TASK-0123. `dead_code` is denied crate-wide (`src/main.rs`), so every new theme field and helper lands with a production caller; FEAT-0003 helpers whose callers are later migrations (`commandbar_key`, `commandbar_splitter`, `section_header`, `info_title`) wait for those steps. TASK-0124 is to be closed won't-fix by the user (not a step).

**Phase 12 decisions (user, 2026-11-23):**
- **D20 Scope:** theme part 1 (palette, focused/track/attention helpers, shared blocks) + TASK-0123. Pane, popup, tab bar, spinner and command bar migrations stay in the Phase 13 outline.

_Phase 11 goal (done, reviewed 2026-11-23):_ discard-and-switch runs only through its confirmation, and the tests drive that real key path, including the merge-state warning; the unchanged-file check hashes without loading the file whole; abort's missing-submodule rule is pinned by a test.

**Phase 11 format:** outcome steps v2 with the TASK-0091 rule and a Tests list per step; every FORBIDDEN_SCOPE line is checked against every edge case (Phase 10 review note). Takes the Phase 10 review follow-ups TASK-0117, TASK-0118 and BUG-0091. The amber theme moves to Phase 12.

**Phase 11 decisions (user, 2026-11-22):**
- **D18 Discard arm:** the Discard branch of `CheckoutOptionPopup::handle_event` (unreachable from keys) is deleted; the tests that drove it go through Enter → `ConfirmAction` → `confirm_discard`.
- **D19 Test seam:** asyncgit gets a `test-hooks` feature that exposes its existing cleanup-failure switch; only gitui's dev-dependency enables it. Production builds never compile it.
- **Not taken:** the parked security items BUG-0020, BUG-0025, BUG-0026, BUG-0030 stay parked (git-parity threat model).

_Phase 10 goal (done, reviewed 2026-11-22):_ discard-and-switch refuses only what git refuses (a bare main repo's HEAD doesn't count, an unchanged `git rm --cached` file doesn't block) and never reports a completed switch as a failure; aborting a merge keeps a populated submodule directory.

**Phase 10 format:** outcome steps v2 with the TASK-0091 rule, a Tests list per step, and named tests (not traces) for every rollback after a write (Phase 9 review process note). Takes the Phase 9 review follow-ups BUG-0087, BUG-0088, BUG-0089, BUG-0090 and TASK-0112. The amber theme moves to Phase 11.

**Phase 10 decisions (user, 2026-11-22):**
- **D16 Staged-deleted, unchanged:** discard-and-switch proceeds when a `git rm --cached` file's content still matches its HEAD blob (BUG-0089); the staged deletion is discarded with the other changes.
- **D17 Cleanup after switch:** once HEAD has moved, the switch stands. A failed merge-state cleanup closes the popup like a success and shows a warning (BUG-0088).

_Phase 9 goal (done, reviewed 2026-11-22):_ aborting a merge or revert and discarding to switch branches never lose untracked files or unrelated edits and leave no stale merge state; a push only ever offers the credentials of the remote it goes to; a force-push refuses when the branch moved under its prompt.

**Phase 9 format:** outcome steps v2 with the TASK-0091 rule (writers and states), plus a Tests list per step. Re-splits the Phase 8 review findings BUG-0070, BUG-0071, BUG-0077, BUG-0078, BUG-0079, BUG-0080. STEP 8A (deferred) is re-split as 9A; STEP 8I (deferred) stays pending as TASK-0100. The amber theme moves to Phase 10.

**Phase 9 decision (user, 2026-11-22):**
- **D15 Discard-and-switch in progress:** a pending merge, revert or cherry-pick is cleared as part of the discard. A rebase or `git am` in progress refuses, changing nothing.

_Phase 8 goal (ran 2026-11-22; 8A and 8I deferred):_ no abort, switch or single keypress loses work or rewrites history unasked; input popups validate and keep what you typed; hints match keys; details, lists and the file view stay correct on small terminals and across revisions.

**Phase 8 decisions (user, 2026-11-21):**
- **D1 Abort:** merge and revert aborts match `git reset --merge`: untracked files and unrelated unstaged edits survive; refuse, changing nothing, if an edit can't be kept.
- **D2 Stale confirmation:** if HEAD, the repo state or the named target changed while the prompt was open, refuse. Nothing runs.
- **D3 Destructive picks:** hard reset and discard-all get a confirmation whose Esc returns to the picker; pickers don't wrap; discard-and-switch never deletes an untracked file, it refuses.
- **D4 Availability:** revert, merge, rebase, log checkout and undo are off unless the repo state is clean. The Stashes tab has no checkout.
- **D5 Push:** push tags confirms and names the remote. Force-push is allowed when only behind, and stays off when equal to upstream.
- **D6 Drafts:** a failed submit keeps popup and text. Esc discards: every open starts clean (create) or with the current value (edit). The commit draft is the exception and persists.
- **D7 No-op input:** a whitespace-only stash message means no message. An unchanged rename or URL just closes.
- **D8 Go to line:** invalid input stays open in red, with no error popup.
- **D9 Hints:** keys win and hints change. Key fixes are limited to rename on the Remote tab, annotate overwriting the tag name, and the `.` pass-through. Delete remote stays `r`.
- **D10 Commit hooks:** a failing prepare-commit-msg doesn't open the popup and keeps the draft. No-verify lasts through failures and resets on success or close.
- **D11 Small panes:** info clips first; message and files keep one row each, whatever is focused.
- **D12 Marks:** follow commits by ID and are dropped once loading finishes without them.
- **D13 Files reload:** follow the selected path, showing the new content from the top; a selection made during loading wins.
- **D14 Edit from a revision:** close the popup stack, switch to Status, edit. A missing file is an error and the popup stays.

_Phase 7 goal (7N landed, reviewed 2026-11-21; log-selection follow-ups parked as BUG-0067 and BUG-0069):_ nothing in the UI stays stuck or shows the wrong state: tab index, loading lists, diff focus and selection, fetch/push availability, hints, error popups for tag/remote-URL failures, single-line inputs, and a fuzzy finder that Esc can cancel.

**Phase 7 pilot (7J–7M, approved 2026-11-21):** outcome steps. Each MUTATION_SPEC item is a required behavior and the coder chooses the implementation. The "Outcome steps" section of `.orrery/skills/repo-rules.md` overrides the exact-wording rules for these steps. 7B–7I are withdrawn.

**Phase 7 pilot v2 (7N, approved 2026-11-21):** outcome steps also list edge cases and "Must still work". The validator traces the callers of changed functions.

_Phase 6 goal (done, reviewed 2026-11-21):_ popups get keys in draw order and don't leak them; panes, searches, highlighting, blame and fetch never stay blank, stuck or silent; file tree and stash list keep working selections and toggles.

_Phase 5 goal (done, reviewed 2026-11-21):_ no handler error exits the TUI, the audited panics are gone, and destructive actions hit the right target, start on the safe option and say what they delete.

_Phase 4 goal (done, reviewed 2026-11-21):_ closed the places where gitui was looser than git or unsafe with credentials, hooks, signing keys, editor launch, clipboard and its own log file (git-parity threat model).

_Phase 3 goal (done, reviewed 2026-11-21):_ clippy --workspace --all-targets -D warnings and cargo test --workspace pass reliably; cargo-deny fails on transitive unsound crates; Linux-only CI landed (2K).

_Phase 2 goal (done, reviewed 2026-11-21):_ the GitHub workflows are Linux-only and correct, `deny.toml` works with cargo-deny 0.20, `chrono` is replaced by `jiff`, `cargo deny check` passes, and the `Makefile` matches CI. Everything but 2A landed; 2A is re-queued as 2K.

**Side findings, bugs and scope lapses** become **pending neb items**, reviewed once at phase end. Every Up Next row has a neb task (`source_ref` = step ID); commits start with `[<TASK-ID>](<scope>)`.

### Up Next

| # | Step | Command | Scope | Target Files | Waits on |
| :---: | :--- | :---: | :--- | :--- | :--- |
| 1 | **STEP 21A** | `/boost` | Apply `theme.foreground`, Layer Nested Spans, Use `O(M log M)` Sweep, and Strengthen `SyntaxText` Tests (Phase 20 `F1`, `F2`, `F4`) | `src/ui/syntax_text.rs` | — |
| 2 | **STEP 21B** | `/goal` | Unified Lenient Per-Field `theme.ron` Loader and Drop `save_patch` Rewriting (`BUG-0101`, `D33`) | `src/ui/style.rs` | `STEP 21A` |
| 3 | **STEP 21C** | `/goal` | Add Semantic Role Keys and Override Precedence to `theme.ron` Loader (`D32`, `D47`) | `src/ui/style.rs` | `STEP 21B` |
| 4 | **STEP 21D** | `/goal` | Document Unified `theme.ron` Syntax, Semantic Roles, and Precedence in `THEMES.md` (`TASK-0140`) | `THEMES.md` | `STEP 21C` |

### Completed

| Step ID | Status | Command | Scope | Target Files |
| :--- | :---: | :---: | :--- | :--- |
| STEP 1A | ✅ | — | Parallel subagent audit (Gemini) | `AUDIT_REPORT.md` |
| STEP 2J | ✅ 7d5fd362 | `/goal` | Pin the Rust toolchain to 1.99.1 | `rust-toolchain.toml` |
| STEP 2A | ↪ withdrawn | `/goal` | Deferred at start (dirty `ci.yml`); re-queued as STEP 2K | `.github/workflows/ci.yml` |
| STEP 2B | ✅ 22d64e25 | `/goal` | Remove upstream workflows, Linux-only release | `.github/workflows/cd.yml`, `nightly.yml`, `brew.yml` |
| STEP 2C | ✅ e4fcbcee | `/goal` | Workspace manifests and dependabot cadence | `Cargo.toml`, member `Cargo.toml`s, `.github/dependabot.yml` |
| STEP 2D | ✅ 3956e754 | `/goal` | `deny.toml` for cargo-deny 0.20 | `deny.toml` |
| STEP 2E | ✅ 78aca30f | `/goal` | jiff dependency, `build.rs` and `time_to_string` | `Cargo.toml`, `build.rs`, `src/components/utils/mod.rs` |
| STEP 2F | ✅ 60dd82f4 | `/goal` | jiff in `LogEntry` and its callers (L1 amendment ratified) | `src/components/utils/logitems.rs`, `src/components/commitlist.rs`, `src/popups/file_revlog.rs` |
| STEP 2G | ✅ 72ded3fd | `/goal` | Drop `chrono` | `Cargo.toml`, `Cargo.lock` |
| STEP 2H | ✅ 16b2a7b8 | `/goal` | Lockfile advisory updates (+ ratatui-widgets 0.3.2 for strum dedupe) | `Cargo.lock`, `asyncgit/Cargo.toml` |
| STEP 2I | ✅ 3afc634c | `/goal` | `Makefile` matches Linux CI | `Makefile`, `.cargo/config.toml` |
| STEP 2K | ✅ ee00a44b | `/goal` | Linux-only CI workflow (re-queued 2A) | `.github/workflows/ci.yml` |
| STEP 3A | ✅ 258d4080 | `/goal` | deny.toml unsound scope, heapless ignores, dead skip-tree | `deny.toml` |
| STEP 3B | ✅ 1ecb26bc | `/goal` | Allow unwrap/expect/panic in tests | `.clippy.toml` |
| STEP 3C | ✅ 556a257d | `/goal` | git2-hooks clippy and python3 hook tests | `git2-hooks/src/lib.rs` |
| STEP 3J | ✅ 2d7ba5cd | `/goal` | gitui clippy: app, options, diff | `src/app.rs`, `src/options.rs`, `src/components/diff.rs` |
| STEP 3D | ✅ 7de34871 | `/goal` | asyncgit clippy: blame, commit, commit_details | `asyncgit/src/sync/{blame,commit,commit_details}.rs` |
| STEP 3E | ✅ 914a716c | `/goal` | asyncgit clippy: logwalker, sync/mod, merge_commit | `asyncgit/src/sync/logwalker.rs`, `asyncgit/src/sync/mod.rs`, `asyncgit/src/sync/branch/merge_commit.rs` |
| STEP 3F | ✅ 92b8df61 | `/goal` | asyncgit clippy: merge_ff, commits_info, hooks | `asyncgit/src/sync/branch/merge_ff.rs`, `asyncgit/src/sync/commits_info.rs`, `asyncgit/src/sync/hooks.rs` |
| STEP 3G | ✅ be414586 | `/goal` | asyncgit clippy: cred, sign, stash | `asyncgit/src/sync/{cred,sign,stash}.rs` |
| STEP 3H | ✅ 88ccd87b | `/goal` | asyncgit clippy: remotes push and tags | `asyncgit/src/sync/remotes/{push,tags}.rs` |
| STEP 3I | ↪ withdrawn | `/boost` | Deferred (agent image lacked gpg tools); re-queued as STEP 3L | `asyncgit/src/revlog.rs`, `asyncgit/src/sync/sign.rs` |
| STEP 3K | ↪ withdrawn | `/goal` | Deferred (PRE_GATE waited on 3I); re-queued as STEP 3M | `src/ui/reflow.rs`, `src/keys/key_config.rs` |
| STEP 3L | ✅ d9580191 | `/boost` | GIT_DIR test in a child process, GNUPGHOME guard (re-queued 3I) | `asyncgit/src/revlog.rs`, `asyncgit/src/sync/sign.rs` |
| STEP 3M | ✅ 6c7855d3 | `/goal` | gitui clippy: reflow, key_config; full gate green (re-queued 3K) | `src/ui/reflow.rs`, `src/keys/key_config.rs` |
| STEP 4A | ✅ 90a3db8d | `/goal` | Credential URL checks | `asyncgit/src/sync/cred.rs` |
| STEP 4B | ✅ 60bf599e | `/goal` | fetch_all keeps credentials on their host | `asyncgit/src/sync/remotes/mod.rs` |
| STEP 4D | ✅ 4b8e56a1 | `/goal` | Hook path: ~ only, regular files, `--` | `git2-hooks/src/hookspath.rs` |
| STEP 4E | ✅ ffe74ceb | `/goal` | SSH key:: literals of any type | `asyncgit/src/sync/sign.rs` |
| STEP 4F | ✅ 80c47289 | `/goal` | No writes through symlinks on discard | `asyncgit/src/sync/utils.rs` |
| STEP 4G | ✅ 6e10b62e | `/boost` | Editor via sh -c, exit status, no drop-guard panic | `src/popups/externaleditor.rs` |
| STEP 4H | ✅ 1b5a5b07 | `/goal` | Clipboard lookup and OSC 52 flush | `src/clipboard.rs` |
| STEP 4I | ✅ 08f7022b | `/goal` | Trace log 0600, no symlink | `src/args.rs` |
| STEP 4J | ✅ f7995523 | `/goal` | Credential prompt clears both inputs | `src/components/cred.rs` |
| STEP 4K | ✅ 8dc7eadb | `/goal` | commit.template expands ~ only | `src/popups/commit.rs` |
| STEP 4C | ✅ 8d452264 | `/goal` | Redact passwords in Debug and logs | `asyncgit/src/sync/cred.rs`, `asyncgit/src/sync/remotes/callbacks.rs` |
| STEP 5A | ✅ 7cd02752 | `/boost` | Error boundaries in App | `src/app.rs` |
| STEP 5J | ✅ f5d20cfd | `/goal` | Reset/checkout popups open on the safe option | `src/popups/reset.rs`, `src/popups/checkout_option.rs` |
| STEP 5K | ✅ 3f79314d | `/goal` | File discard prompt names the path | `src/popups/confirm.rs`, `src/strings.rs` |
| STEP 5L | ✅ 0cb2aa18 | `/goal` | Tighten an existing trace log to 0600 | `src/args.rs` |
| STEP 5B | ✅ 10c7fb9c | `/boost` | Delete the right remote branch | `src/app.rs`, `src/popups/push.rs` |
| STEP 5C | ✅ 2f3d4d0a | `/goal` | Tag delete without remote, unstage-all errors | `src/app.rs`, `src/components/changes.rs` |
| STEP 5D | ✅ b6c9f071 | `/goal` | Tree underflow panics | `filetreelist/src/filetreeitems.rs`, `src/components/utils/statustree.rs` |
| STEP 5E | ✅ 682bb6a0 | `/goal` | Commit list and status tree panics | `src/components/commitlist.rs`, `src/components/status_tree.rs`, `src/components/utils/filetree.rs` |
| STEP 5F | ✅ 6f02c395 | `/goal` | Tag, blame, remote list panics | `src/popups/taglist.rs`, `src/popups/blame_file.rs`, `src/popups/remotelist.rs` |
| STEP 5G | ✅ aa9ee1ec | `/goal` | Branch list status error | `src/popups/branchlist.rs` |
| STEP 5H | ✅ f1d5782d | `/goal` | Cancel credentials cancels push/push-tags | `src/popups/push.rs`, `src/popups/push_tags.rs` |
| STEP 5I | ✅ e6ec537b | `/goal` | Cancel and preflight errors in pull/fetch | `src/popups/pull.rs`, `src/popups/fetch.rs` |
| STEP 6A | ✅ 4886b671 | `/goal` | Popup event order = reverse draw order | `src/app.rs` |
| STEP 6D | ✅ 63a59df4 | `/goal` | Panes come back after blame/history | `src/tabs/files.rs`, `src/components/changes.rs`, `src/tabs/stashing.rs` |
| STEP 6F | ✅ e50b2d2d | `/goal` | File tree keeps a valid selection | `filetreelist/src/filetree.rs`, `filetreelist/src/filetreeitems.rs` |
| STEP 6H | ✅ 34faeed8 | `/goal` | REMOTES bit, branch list refresh, truncation | `src/queue.rs`, `src/popups/branchlist.rs`, `src/popups/submodules.rs` |
| STEP 6I | ✅ 8f8fe527 | `/goal` | Show fetch errors | `asyncgit/src/fetch_job.rs`, `src/popups/fetch.rs` |
| STEP 6J | ✅ b9e2efe9 | `/goal` | Blame errors stop the spinner | `asyncgit/src/blame.rs`, `src/popups/blame_file.rs` |
| STEP 6B | ✅ 352989c7 | `/goal` | Modal popups consume their keys | `src/popups/revision_files.rs`, `src/popups/taglist.rs`, `src/popups/inspect_commit.rs` |
| STEP 6C | ✅ 62d80cf9 | `/goal` | Stash list keys, fuzzy nav, tab-switch refresh | `src/tabs/stashlist.rs`, `src/popups/fuzzy_find.rs`, `src/app.rs` |
| STEP 6E | ✅ 433f8465 | `/goal` | Search/highlight finish while tab hidden | `src/tabs/revlog.rs`, `src/tabs/files.rs` |
| STEP 6G | ✅ 6c1f2f14 | `/goal` | Stashing tab honors the untracked toggle | `src/tabs/stashing.rs` |
| STEP 7A | ✅ b4eecc8c | `/goal` | Bad tab index, Typechange symbol, key symbol errors | `src/options.rs`, `src/components/status_tree.rs`, `src/keys/symbols.rs` |
| STEP 7B | ↪ withdrawn | `/goal` | Deferred (spec defect TASK-0082); replaced by STEP 7J | `src/components/diff.rs` |
| STEP 7D | ↪ withdrawn | `/goal` | Not run (pilot re-plan); replaced by STEP 7K and 7L | `src/tabs/revlog.rs`, `src/strings.rs`, `src/popups/confirm.rs` |
| STEP 7E | ↪ withdrawn | `/goal` | Not run (pilot re-plan); replaced by STEP 7K | `src/components/textinput.rs`, `vim_style_key_config.ron` |
| STEP 7F | ↪ withdrawn | `/goal` | Not run (pilot re-plan); replaced by STEP 7L | `src/components/revision_files.rs` |
| STEP 7G | ↪ withdrawn | `/goal` | Not run (pilot re-plan); replaced by STEP 7M | `src/components/utils/statustree.rs`, `src/components/commitlist.rs` |
| STEP 7H | ↪ withdrawn | `/goal` | Not run (pilot re-plan); replaced by STEP 7L | `src/popups/taglist.rs`, `src/popups/remotelist.rs` |
| STEP 7I | ↪ withdrawn | `/goal` | Not run (pilot re-plan); replaced by STEP 7K | `src/popups/fuzzy_find.rs` |
| STEP 7C | ↪ withdrawn | `/goal` | Not run (pilot re-plan); replaced by STEP 7J | `src/tabs/status.rs` |
| STEP 7J | ✅ 8e1f07f6 | `/goal` | Status Tab and Diff Behave Correctly | `src/components/*`, `src/tabs/status.rs`, `src/strings.rs` |
| STEP 7K | ✅ 0e69200b | `/goal` | Keys and Hints Do What They Say | `src/components/textinput.rs`, `src/popups/*`, `src/tabs/revlog.rs`, `src/strings.rs`, `vim_style_key_config.ron` |
| STEP 7L | ✅ 188e3826 | `/goal` | Failures and Confirmations Tell the Truth | `src/components/revision_files.rs`, `src/popups/*`, `src/strings.rs` |
| STEP 7M | ✅ d5fd91ec | `/goal` | Selections Survive a Refresh | `src/components/utils/*`, `src/components/commitlist.rs` |
| STEP 7N | ✅ 961636ad | `/boost` | Phase 7 Review Fixes | `src/components/*`, `src/tabs/*`, `src/popups/taglist.rs`, `src/strings.rs` |
| STEP 8A | ↪ withdrawn | `/boost` | Deferred twice; re-split as STEP 9A (BUG-0070) | `asyncgit/src/sync/merge.rs`, `asyncgit/src/sync/reset.rs`, `src/strings.rs` |
| **STEP 8B** | ✅ 72eea2cc | `/boost` | A Failed Switch Discards Nothing (follow-ups in 9B) | `asyncgit/src/sync/branch/mod.rs`, `asyncgit/src/sync/status.rs`, `asyncgit/src/sync/mod.rs`, `src/popups/checkout_option.rs` |
| **STEP 8C** | ✅ | `/boost` | Confirm Revert and Detached Checkout | `src/app.rs`, `src/gitui.rs`, `src/queue.rs`, `src/strings.rs`, `src/popups/confirm.rs` +5 |
| **STEP 8D** | ✅ | `/boost` | Confirm Merge, Rebase and Submodule Update | `src/app.rs`, `src/queue.rs`, `src/strings.rs`, `src/popups/confirm.rs`, `src/popups/branchlist.rs` +3 |
| **STEP 8E** | ✅ | `/boost` | Confirm Hard Reset, Discard and Undo | `src/app.rs`, `src/queue.rs`, `src/strings.rs`, `src/popups/confirm.rs`, `src/popups/reset.rs` +4 |
| **STEP 8F** | ✅ 0d5c04ae | `/boost` | Pushes and Prompts Name Their Targets (follow-ups in 9C, 9D) | `src/app.rs`, `src/queue.rs`, `src/strings.rs`, `src/popups/confirm.rs`, `src/popups/push.rs` +6 |
| **STEP 8G** | ✅ | `/boost` | Branch and Tag Input Is Validated | `src/popups/create_branch.rs`, `src/popups/rename_branch.rs`, `src/popups/tag_commit.rs`, `src/components/textinput.rs`, `src/strings.rs` +2 |
| **STEP 8H** | ✅ | `/boost` | Remote Input Is Validated | `src/popups/create_remote.rs`, `src/popups/rename_remote.rs`, `src/popups/update_remote_url.rs`, `src/strings.rs`, `asyncgit/src/sync/remotes/mod.rs` |
| STEP 8I | ↪ withdrawn | `/goal` | Deferred; stays pending as TASK-0100 | `src/app.rs`, `src/popups/stashmsg.rs`, `src/popups/goto_line.rs`, `src/popups/submodules.rs`, `src/strings.rs` |
| **STEP 8J** | ✅ | `/boost` | Commit Popup Follows git | `src/app.rs`, `src/popups/commit.rs`, `src/strings.rs` |
| **STEP 8K** | ✅ | `/boost` | Popup Hints Match Their Keys | `src/app.rs`, `src/gitui.rs`, `src/strings.rs`, `src/components/mod.rs`, `src/popups/*` |
| **STEP 8L** | ✅ | `/boost` | List and Diff Hints Match Their Keys | `src/strings.rs`, `src/components/diff.rs`, `src/popups/branchlist.rs`, `src/popups/remotelist.rs`, `src/popups/inspect_commit.rs` +4 |
| **STEP 8M** | ✅ | `/boost` | Commit Details Fit Small Terminals | `src/components/commit_details/*` |
| **STEP 8N** | ✅ | `/goal` | Scrolling Survives Resize | `src/components/utils/scroll_vertical.rs`, `src/components/utils/scroll_horizontal.rs`, `src/components/syntax_text.rs`, `src/components/commit_details/details.rs`, `src/ui/stateful_paragraph.rs` +1 |
| **STEP 8O** | ✅ c12a21bb | `/boost` | Marks and Column Widths | `src/components/commitlist.rs`, `src/components/utils/mod.rs`, `src/tabs/revlog.rs`, `src/tabs/stashlist.rs` |
| **STEP 8P** | ✅ 25cc85c7 | `/boost` | Files View Follows Its Revision | `src/app.rs`, `src/gitui.rs`, `src/queue.rs`, `src/popup_stack.rs`, `src/strings.rs` +5 |
| **STEP 9A** | ✅ | `/boost` | Abort Undoes Only the Merge (re-split 8A; follow-up BUG-0090 in 10D) | `asyncgit/src/sync/merge.rs`, `asyncgit/src/sync/mod.rs`, `src/strings.rs` |
| **STEP 9B** | ✅ | `/boost` | Discard-and-Switch Checks First, Leaves a Clean Target (follow-ups in 10A–10C) | `asyncgit/src/sync/branch/mod.rs`, `asyncgit/src/sync/mod.rs`, `src/popups/checkout_option.rs` |
| **STEP 9C** | ✅ | `/boost` | Push Credentials Come From the Target Remote | `asyncgit/src/sync/cred.rs`, `asyncgit/src/sync/mod.rs`, `src/popups/push.rs`, `src/popups/push_tags.rs`, `src/app.rs` |
| **STEP 9D** | ✅ 1724dad1 | `/goal` | Force-Push Refuses a Moved Branch | `src/popups/confirm.rs`, `src/app.rs` |
| **STEP 10A** | ✅ | `/goal` | A Bare Main Repo Doesn't Hold a Branch | `asyncgit/src/sync/branch/mod.rs`, `src/popups/checkout_option.rs` |
| **STEP 10B** | ✅ | `/goal` | An Unchanged Staged Deletion Doesn't Block the Switch (follow-up BUG-0091 in 11C) | `asyncgit/src/sync/branch/mod.rs`, `src/popups/checkout_option.rs` |
| **STEP 10C** | ✅ 0eda2eb3 | `/boost` | A Switch That Moved HEAD Is Reported as Done (follow-up TASK-0117 in 11B) | `asyncgit/src/sync/branch/mod.rs`, `asyncgit/src/sync/mod.rs`, `src/popups/checkout_option.rs` |
| **STEP 10D** | ✅ 5d293dfa | `/goal` | Abort Keeps a Populated Submodule (follow-up TASK-0118 in 11D) | `asyncgit/src/sync/merge.rs` |
| **STEP 11A** | ✅ | `/goal` | Discard Runs Only Through Its Confirmation | `src/popups/checkout_option.rs` |
| **STEP 11B** | ✅ | `/boost` | The Merge-State Warning Is Tested on the Real Path (follow-up TASK-0123 in 12E) | `asyncgit/Cargo.toml`, `Cargo.toml`, `asyncgit/src/sync/branch/mod.rs`, `src/popups/checkout_option.rs` |
| **STEP 11C** | ✅ fe4e0072 | `/goal` | Unchanged-File Check Streams the Hash | `asyncgit/src/sync/branch/mod.rs` |
| **STEP 11D** | ✅ a390ed45 | `/goal` | Abort With a Missing Submodule Dir Is Tested | `asyncgit/src/sync/merge.rs` |
| **STEP 12A** | ✅ | `/goal` | The Default Theme Is Amber (follow-ups BUG-0092, BUG-0093 in 13B, 13C) | `src/ui/style.rs`, `THEMES.md` |
| **STEP 12B** | ✅ | `/goal` | Focused Borders and Scrollbar Tracks Use Theme Colors (follow-up BUG-0094 in 13A) | `src/ui/style.rs`, `src/ui/scrollbar.rs`, `THEMES.md` |
| **STEP 12C** | ✅ | `/goal` | Shared Plain Blocks With Padded Titles | `src/ui/mod.rs`, `src/ui/style.rs`, `src/ui/scrolllist.rs`, `src/components/mod.rs`, `src/popups/mod.rs` +3 |
| **STEP 12D** | ✅ 3692ac08 | `/goal` | Attention Blocks Come From the Theme | `src/ui/mod.rs`, `src/ui/style.rs`, `src/tabs/status.rs`, `src/tabs/revlog.rs`, `THEMES.md` |
| **STEP 12E** | ✅ a5936b4c | `/goal` | Discard Confirm Is Tested Through the App | `src/app.rs`, `src/popups/msg.rs` |
| **STEP 13A** | ✅ | `/goal` | The Scrollbar Thumb Has Its Own Color | `src/ui/style.rs`, `src/ui/scrollbar.rs`, `THEMES.md` |
| **STEP 13B** | ✅ | `/boost` | Existing Theme Files Keep Their Look (follow-ups BUG-0095, BUG-0097, TASK-0137 in 14A, 14B) | `src/ui/style.rs`, `THEMES.md` |
| **STEP 13C** | ✅ a6fd16f9 | `/goal` | Amber Only on Truecolor Terminals (follow-up BUG-0096 in 14B) | `src/ui/style.rs`, `THEMES.md`, `README.md` |
| **STEP 14A** | ✅ 93ab6f31 | `/goal` | The Theme Base Is Read Leniently and Never Rewritten (follow-up BUG-0098 in 15A) | `src/ui/style.rs` |
| **STEP 14B** | ✅ 51376e33 | `/goal` | Base-Less Theme Files Say How to Get Amber (follow-ups TASK-0140, BUG-0099 in 15B, 15C) | `src/ui/style.rs`, `THEMES.md`, `CHANGELOG.md` |
| **STEP 15A** | ✅ 9bad38e8 | `/goal` | A Base File Keeps Its Bare Colors (follow-up BUG-0101 in Phase 19) | `src/ui/style.rs`, `THEMES.md` |
| **STEP 15B** | ✅ a2ff302b | `/goal` | The Base-Less Notice Is Tested | `src/ui/style.rs` |
| **STEP 15C** | ✅ 2ebd4272 | `/goal` | The Changelog Names the Amber Default | `CHANGELOG.md` |
| **STEP 15D** | ✅ 09940160 | `/goal` | The Frame Is Painted With the Canvas Color (follow-up BUG-0100 in Phase 20) | `src/ui/style.rs`, `src/app.rs`, `THEMES.md` |
| **STEP 15E** | ✅ 31ca70d1 | `/goal` | The Tab Bar Uses the Amber Chrome | `src/ui/style.rs`, `src/app.rs`, `THEMES.md` |
| **STEP 15F** | ✅ 70610e7a | `/goal` | The Spinner Uses the Theme | `src/spinner.rs`, `src/gitui.rs`, `src/ui/style.rs` |
| **STEP 16A** | ✅ 8f456616 | `/goal` | Exclude Tracker and Orrery Files From `tombi` | `tombi.toml` |
| **STEP 16B** | ✅ 31b0c718 | `/goal` | Fix the Empty-Diff Focus Test Race (`BUG-0076`) | `src/tabs/status.rs` |
| **STEP 16C** | ✅ 230e8ca0 | `/goal` | Update `url` Lockfile Dependency Past `RUSTSEC-2026-0592` | `Cargo.lock` |
| **STEP 16D** | ✅ 04e80763 | `/goal` | Align Linux `ci.yml`, `cd.yml`, and `Makefile` Parity | `.github/workflows/ci.yml`, `.github/workflows/cd.yml`, `Makefile` |
| **STEP 16E** | ✅ f2b57dc5 | `/goal` | Remove Upstream `.github` Leftovers | `.github/FUNDING.yml`, `.github/stale.yml` |
| **STEP 17A** | ✅ 0174030e | `/goal` | Trusted Global-Only Git Config Reader (`FEAT-0001`; follow-ups `BUG-0106`, `TASK-0158` in `18D`) | `asyncgit/src/sync/config.rs`, `asyncgit/src/sync/mod.rs` |
| **STEP 17B** | ✅ b8577231 | `/boost` | Harden External Editor Launch and Target Containment (`BUG-0025`, `BUG-0026`; follow-ups `BUG-0103`–`BUG-0105` in `18E`) | `src/popups/externaleditor.rs` |
| **STEP 17C** | ✅ 43e865dc | `/goal` | Safe `create_hook` Permissions Without `chmod` or Unwraps (`BUG-0021`) | `git2-hooks/src/lib.rs`, `asyncgit/src/sync/hooks.rs` |
| STEP 17D | ↪ withdrawn | `/boost` | Deferred (`BUG-0102` `ETXTBSY` race); re-queued as `STEP 18B` (`BUG-0020`) | `git2-hooks/src/lib.rs`, `git2-hooks/src/error.rs`, `src/popups/commit.rs` |
| STEP 17E | ↪ withdrawn | `/goal` | Deferred (`BUG-0102` `ETXTBSY` race); re-queued as `STEP 18C` (`BUG-0023`) | `git2-hooks/src/error.rs`, `git2-hooks/src/lib.rs`, `asyncgit/src/sync/hooks.rs` |
| **STEP 17F** | ✅ e1918c76 | `/goal` | Validate `--theme`, `-d`, and `-w` CLI Paths (`BUG-0030`, `BUG-0035`) | `src/args.rs` |
| **STEP 18A** | ✅ dbf297cf | `/goal` | Retry Hook Spawn on `ETXTBSY` (`BUG-0102`) | `git2-hooks/src/hookspath.rs` |
| **STEP 18B** | ✅ 93114b2c | `/boost` | Safe Atomic `COMMIT_EDITMSG` Handling (`BUG-0020`, re-queued `17D`) | `git2-hooks/src/lib.rs`, `git2-hooks/src/error.rs`, `src/popups/commit.rs` |
| **STEP 18C** | ✅ 57b5dbab | `/goal` | Validate `pre-push` Hook Ref Names (`BUG-0023`, re-queued `17E`) | `git2-hooks/src/error.rs`, `git2-hooks/src/lib.rs`, `asyncgit/src/sync/hooks.rs` |
| **STEP 18D** | ✅ b335fada | `/goal` | Trusted Repo-Aware Global Config With `includeIf` and Positive Test (`BUG-0106`, `TASK-0158`) | `asyncgit/src/sync/config.rs`, `asyncgit/src/sync/mod.rs` |
| **STEP 18E** | ✅ 7a5f3208 | `/boost` | Fix External Editor `--`, `~/`/`VAR=val` Parsing, Unset `PATH`, and `includeIf` Wiring (`BUG-0103`–`BUG-0106`; follow-up `BUG-0107` in `19A`) | `src/popups/externaleditor.rs` |
| **STEP 19A** | ✅ 737397ad | `/goal` | Harden Unix Editor Tokenizer Against Shell Operators, Command Substitution, and `PATH=` Overrides (`BUG-0107`; follow-up `BUG-0110` in `20C`) | `src/popups/externaleditor.rs` |
| **STEP 19B** | ✅ 8fc1ef28 | `/boost` | Eliminate `heapless 0.8` From the Dependency Graph (`BUG-0060`, `RUSTSEC-2026-0574..0582`; follow-ups `BUG-0109` in `20B`, `BUG-0111` in `20D`) | `asyncgit/Cargo.toml`, `Cargo.toml`, `Cargo.lock`, `asyncgit/src/*.rs`, `.clippy.toml` +5 |
| STEP 19C | ↪ withdrawn | `/boost` | Deferred (`TASK-0169` `emoji.rs` `clippy::non_std_lazy_statics`); re-queued as `STEP 20A` (`TASK-0167`, `TASK-0169`) | `Cargo.toml`, `Cargo.lock`, `src/ui/syntax_text.rs`, `src/ui/style.rs`, `THEMES.md` |
| STEP 19D | ↪ withdrawn | `/goal` | Deferred (`PRE_GATE` waited on `19C`); re-queued as `STEP 20B` (`BUG-0109`, `TASK-0168`) | `deny.toml` |
| **STEP 20A** | ✅ dc7aecff | `/boost` | Replace `syntect`/`two-face` With a `bincode`-Free Highlighter and Migrate `emoji.rs` to `std::sync::LazyLock` (`TASK-0167`, `TASK-0169`, `RUSTSEC-2025-0141`) | `Cargo.toml`, `Cargo.lock`, `src/components/utils/emoji.rs`, `src/ui/syntax_text.rs`, `src/ui/style.rs`, `THEMES.md` |
| **STEP 20B** | ✅ 9c1f0c4b | `/goal` | Align `git2-hooks` `gix-path`, Drop Unused `parking_lot_core`, and Empty `deny.toml` Advisory Ignores (`BUG-0109`, `TASK-0168`) | `git2-hooks/Cargo.toml`, `Cargo.toml`, `Cargo.lock`, `deny.toml` |
| **STEP 20C** | ✅ d9abb415 | `/goal` | Reject POSIX `\\\n` Line Continuation Bypasses in Unix External Editor Validator (`BUG-0110`) | `src/popups/externaleditor.rs` |
| **STEP 20D** | ✅ 490b12ff | `/goal` | Reset `AsyncLog::current_head` on `fetch_helper` Failure, Guard Pre-Spawn `pending`, and Add Error-Path Tests (`BUG-0111`) | `asyncgit/src/revlog.rs` |

### User Step: IMAGE

The Orrery agent image now installs `gnupg gpgsm openssh-client python3-yaml` (Dockerfile at `/srv/docker-llms/orrery/cli-agents/Dockerfile`). Rebuild it under the same tag, then check the tools:

```bash
rm -rf /tmp/nebsrc && mkdir -p /tmp/nebsrc && git -C /srv/devshare/Nebulous archive HEAD | tar -x -C /tmp/nebsrc
```

```bash
docker build --build-context agybin="$HOME/.gemini/bin" --build-context geminicfg="$HOME/.gemini/config" --build-context nebsrc=/tmp/nebsrc -t orrery-cli-agents:cc2.1.318-agy1.5.13-rs1.99.1-neb /srv/docker-llms/orrery/cli-agents
```

```bash
docker run --rm --entrypoint bash orrery-cli-agents:cc2.1.318-agy1.5.13-rs1.99.1-neb -c 'command -v gpg gpgsm ssh-keygen && python3 -c "import yaml" && echo IMAGE_OK'
```

### User Step: FETCH

Warm the host cache so the host-side `phased:step_check` gate can build, then capture the baseline Phase 3 is written from (Claude can't run cargo in this repo):

```bash
cargo fetch --locked
```

```bash
mkdir -p docs/baseline && cargo clippy --workspace --all-targets --keep-going -- -D warnings 2>&1 | tee docs/baseline/clippy.txt; cargo test --workspace --no-fail-fast 2>&1 | tee docs/baseline/test.txt
```

### Future phases

Outlines only (goal + step titles). Full step blocks are written in a fresh `phase-plan` session before each phase starts.

**Prior direction decisions (2026-11-24; D32 and D33 retained, D31 and D34 superseded below):**
- **D32 Parser:** one theme parser. Each field may be written `Some(x)` or bare `x`, mixed freely in one file (BUG-0101). New role keys each drive a group of fields; the existing per-field keys still load and win over a role.
- **D33 No rewrite:** git-tuit never writes `theme.ron`. The old-format conversion (`save_patch`) is dropped; old-format files load as written.

**Direction reset decisions (user, 2026-12-01, superseding D31, D34, and the Phase 4 git-parity exemption):**
- **D35 Phase order:** 16 Linux CI/CD stabilization first (routine), 17 application security hardening (routine), 18 zero-ignore supply-chain remediation (risky), 19 unified theme parser & role customizability (risky), 20 full Amber CRT chrome migration (routine), 21 Linux usability polish, snapshots & Linux sign-off (routine), 22 macOS & Windows expansion (risky, gated on Phase 21 sign-off).
- **D36 Security & zero advisory ignores:** unpark and resolve all remaining `P1`/`P2` audit security items (`BUG-0020`, `BUG-0021`, `BUG-0023`, `BUG-0025` + `FEAT-0001`, `BUG-0026`, `BUG-0030`, `BUG-0035`) AND eliminate the remaining `bincode` (`RUSTSEC-2025-0141`) and `heapless` (`RUSTSEC-2026-0574..0582`) advisory ignores in `deny.toml`, using dependency swaps if required.
- **D37 Styling & customizability:** finish full Amber CRT chrome across command bar, panes, tags, and popups alongside the unified role-based `theme.ron` loader (`D32`, `D33`); drop the base-less UI command-bar nag banner (`D34` dropped; `TASK-0140` closes without UI banner).
- **D38 Multi-OS gate:** add macOS (`aarch64-apple-darwin`, `x86_64-apple-darwin`) and Windows (`x86_64-pc-windows-msvc`) CI/CD and release builds strictly after Linux usability and full theming are signed off.

- **Phase 22 — Full Amber CRT UI chrome migration (routine).** Goal: complete porting the Nebulous/Orrery Amber CRT aesthetic across the command bar, all workspace panes, tag labels, and all modal popups with zero `Color::Reset` holes or mixed border styles.
  - Done when: the command bar renders themed key badges and splitters (`FEAT-0005`, `P3-05`); all primary panes (`Status`, `Revlog`, `Files`, `Stashing`, `StashList`, `Details`, `Diff`, `SyntaxText`, `TextInput`) use the shared plain-border blocks, padded titles, and `section_header`/`info_title` helpers (`TASK-0008`, `P3-06`, `FEAT-0003`); unselected tag labels paint on the canvas instead of `Color::Reset` (`BUG-0100`); every `Clear`-based popup repaints `panel_bg` and uses `ui::popup_block`, fixing `MsgPopup::show_info` and `ExternalEditorPopup` styles (`TASK-0009`, `P3-07`, `FEAT-0002`).
  - Steps: Command Bar Key Badges and Splitters (`FEAT-0005`) · Migrate Status, Stashing, and Diff Panes (`TASK-0008` part 1) · Migrate Log, Details, and Files Panes + Tag Canvas Paint (`TASK-0008` part 2, `BUG-0100`) · Migrate Core Dialog, Input, and Editor Popups (`TASK-0009` part 1) · Migrate List, Remote, and Inspection Popups (`TASK-0009` part 2)
- **Phase 23 — Linux usability polish, snapshots & Linux sign-off (routine).** Goal: resolve the remaining high/medium Linux usability bugs, update `insta` snapshots and `README.md` to match the completed Amber CRT UI, and sign off on the Linux release build before starting additional OS targets.
  - Done when: failed history loads surface an error instead of panicking in the rayon worker (`BUG-0075`); the command bar lays out cleanly on narrow terminals without blank leading rows (`BUG-0058`, `P2-24`); medium usability bugs (`BUG-0067` log selection vs pending restore, `BUG-0073` remote tag delete `pre-push` ref, `BUG-0081` blocked commit key consumption, `BUG-0082` `core.commentChar=auto`) are fixed; all `insta` snapshots and `README.md` reflect the finished Amber CRT UI (`TASK-0010`); user confirms Linux sign-off.
  - Steps: Surface History Load Failures Without Panicking (`BUG-0075`) · Command Bar Layout on Narrow Terminals (`BUG-0058`) · Log Selection Restore and Blocked Commit Key Polish (`BUG-0067`, `BUG-0081`) · Remote Tag `pre-push` Ref and `core.commentChar=auto` (`BUG-0073`, `BUG-0082`) · Update `insta` Snapshots and `README.md` for Linux Sign-Off (`TASK-0010`)
- **Phase 24 — Cross-platform expansion: macOS & Windows (risky, gated on Phase 23 sign-off).** Goal: bring the hardened, usable, Amber-themed app to macOS (`aarch64-apple-darwin`, `x86_64-apple-darwin`) and Windows (`x86_64-pc-windows-msvc`) with full CI build/lint/test/advisory parity and release packaging.
  - Done when: platform-conditional paths in `git2-hooks`, `asyncgit` (signing, credentials, paths), `clipboard`, `externaleditor`, and `args` compile and pass tests cleanly on macOS and Windows; `deny.toml` `[graph].targets` covers Linux (`gnu` + `musl`), macOS (`aarch64` + `x86_64`), and Windows (`x86_64-pc-windows-msvc`) with zero advisory ignores; `.github/workflows/ci.yml` runs Linux, macOS, and Windows matrices; `.github/workflows/cd.yml` builds and publishes release artifacts for Linux (`musl`), macOS (`aarch64` + `x86_64`), and Windows (`x86_64`).
  - Steps: Audit and Fix macOS/Windows Conditional Compilation & Security Paths · Expand `deny.toml` Target Graph to macOS and Windows · Add macOS (`aarch64` + `x86_64`) and Windows (`x86_64` MSVC) Jobs to `ci.yml` · Add macOS and Windows Release Packaging to `cd.yml`

### Open Questions

- **Q3 (Phase 24, D38):** should Windows releases in `cd.yml` ship `.zip`/`.tar.gz` archives only, or also build an `.msi` installer via `wix/` (currently in `**Forbidden paths:**`)? Ask at `/phase-plan 24` after Linux sign-off.

### Parked

Tracked in neb: `neb list --status pending`. Reviewed at phase end; only picked items become steps.

---

## Phase 2: Linux-only CI and supply chain

### STEP 2J: Pin the Rust Toolchain

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2J: Pin rust-toolchain.toml to 1.99.1 so rustfmt, clippy and cargo give the same result on the host gate, in the agent container and in CI's lint job.

[SCOPE_LOCK]
ALLOWED_FILES:
  - rust-toolchain.toml
READ_ONLY_REFS:
  - rust-toolchain.toml:1-3 (current: channel = "stable", profile = "default")
  - Agent image toolchain is named `1.99.1-x86_64-unknown-linux-gnu`; floating `stable` pulled 1.100.0, whose rustfmt reformats asyncgit/src/sync/reword.rs:32, src/app.rs:1182, src/components/commitlist.rs:354 and src/popups/branchlist.rs:418 (TASK-0020).
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't reformat any .rs file.

[PRE_GATE]
true

[MUTATION_SPEC]
1. rust-toolchain.toml: replace the whole file with exactly:

[toolchain]
channel = "1.99.1"
profile = "default"
components = ["clippy", "rustfmt"]

   Why: `stable` floats to whatever rustup last installed, so fmt results differ between environments. 1.99.1 is the toolchain in the agent image and on the host. CI's build/test matrix still chooses its own toolchain through RUSTUP_TOOLCHAIN.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml && grep -qF 'components = ["clippy", "rustfmt"]' rust-toolchain.toml && rustc --version | grep -qF 'rustc 1.99.1'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2A: Linux-Only CI Workflow

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2A: Replace .github/workflows/ci.yml with a Linux-only workflow (stable + MSRV 1.88 build/test/clippy, musl build/test, fmt/tombi/cargo-deny lints) so CI stops running upstream-only jobs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
READ_ONLY_REFS:
  - AUDIT_REPORT.md:61-73 (P0-01..P0-06, P1-01, P2-01)
  - rust-toolchain.toml (pinned to channel = "1.99.1" by STEP 2J; the RUSTUP_TOOLCHAIN env var overrides it, which is how the stable and 1.88 matrix legs pick their toolchain; the lint job sets no RUSTUP_TOOLCHAIN so rustfmt matches the pin)
  - Makefile:55-62 (musl build targets; not used by the new workflow)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't edit Makefile, cd.yml, nightly.yml or brew.yml here (later steps).

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. .github/workflows/ci.yml: replace the whole file with exactly this content (2-space YAML indentation, LF line endings, trailing newline):

name: CI

on:
  push:
    branches: [master]
  pull_request:
    branches: [master]

env:
  CARGO_TERM_COLOR: always

jobs:
  build:
    name: Build (${{ matrix.rust }})
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        rust: [stable, "1.88"]
    env:
      RUSTUP_TOOLCHAIN: ${{ matrix.rust }}
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: dtolnay/rust-toolchain@master
        with:
          toolchain: ${{ matrix.rust }}
          components: clippy

      - name: Restore cargo cache
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: ci-${{ matrix.rust }}

      # gpgsm: needed by the x509 signing e2e test
      - name: Install commit-signing tools
        run: sudo apt-get update && sudo apt-get install -y gpgsm

      - name: Build Debug
        run: cargo build --workspace --locked

      - name: Run tests
        run: cargo test --workspace --locked

      - name: Run clippy
        run: cargo clippy --workspace --all-targets -- -D warnings

      - name: Build Release
        run: cargo build --release --locked

      - name: Binary Size
        run: ls -l ./target/release/gitui

  build-linux-musl:
    name: Build musl
    runs-on: ubuntu-latest
    env:
      RUSTUP_TOOLCHAIN: stable
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: x86_64-unknown-linux-musl

      - name: Restore cargo cache
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: ci-musl

      # gpgsm: needed by the x509 signing e2e test
      - name: Install musl and commit-signing tools
        run: sudo apt-get update && sudo apt-get install -y musl-tools gpgsm

      - name: Build Debug
        run: |
          cargo build --target x86_64-unknown-linux-musl --locked
          ./target/x86_64-unknown-linux-musl/debug/gitui --version

      - name: Build Release
        run: |
          cargo build --release --target x86_64-unknown-linux-musl --locked
          ./target/x86_64-unknown-linux-musl/release/gitui --version
          ls -l ./target/x86_64-unknown-linux-musl/release/gitui

      - name: Run tests
        run: cargo test --workspace --target x86_64-unknown-linux-musl --locked

  linting:
    name: Lints
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      # no RUSTUP_TOOLCHAIN here: rustfmt must match rust-toolchain.toml
      - name: Install Rust
        uses: dtolnay/rust-toolchain@1.99.1
        with:
          components: rustfmt

      - name: Restore cargo cache
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: ci-lint

      - name: rustfmt
        run: cargo fmt --all -- --check

      - name: tombi install
        uses: tombi-toml/setup-tombi@v1
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          version: '0.9.0'

      - name: tombi check
        run: tombi format --check

      - name: cargo-deny install
        uses: taiki-e/install-action@v2
        with:
          tool: cargo-deny@0.20.2

      - name: cargo-deny checks
        run: cargo deny check

   Why: removes the daily cron (P0-01), non-Linux/nightly legs (P0-02), `make clippy` (P0-03), the broken musl matrix/apt/target/install steps (P0-04), the five upstream-only jobs (P0-05), fmt without --all (P0-06), the unpinned source-built cargo-deny (P1-01), and the cache-key / `rustup override` drift (P2-01). The clippy and deny steps will stay red in CI until Phases 2–3 land; that is expected.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && { ! python3 -c 'import yaml' 2>/dev/null || python3 -c 'import yaml; yaml.safe_load(open(".github/workflows/ci.yml"))'; } && ! grep -qE '^[[:space:]]+schedule:' .github/workflows/ci.yml && ! grep -qE 'macos-latest|windows-latest|nightly|armkeil|actions-rs/|rustup override|make clippy' .github/workflows/ci.yml && grep -qE 'rust: \[stable, "1\.88"\]' .github/workflows/ci.yml && grep -qF 'cargo clippy --workspace --all-targets -- -D warnings' .github/workflows/ci.yml && grep -qF 'cargo fmt --all -- --check' .github/workflows/ci.yml && grep -qF 'tool: cargo-deny@0.20.2' .github/workflows/ci.yml && grep -qF 'uses: dtolnay/rust-toolchain@1.99.1' .github/workflows/ci.yml && grep -qF 'sudo apt-get update && sudo apt-get install -y musl-tools gpgsm' .github/workflows/ci.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2B: Remove Upstream Workflows and Make Release Linux-Only

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2B: Delete the upstream nightly and Homebrew workflows and replace cd.yml with a Linux-only (musl) tag release, so no workflow needs upstream secrets or non-Linux runners.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/cd.yml
  - .github/workflows/nightly.yml (DELETE)
  - .github/workflows/brew.yml (DELETE)
READ_ONLY_REFS:
  - AUDIT_REPORT.md:69-71 (P0-07..P0-09)
  - Makefile:44-59 (release-linux-musl → build-linux-musl-release; both targets stay in STEP 2I)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't edit ci.yml or Makefile.

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. Delete `.github/workflows/nightly.yml` (P0-07: upstream S3 nightly cron with missing secrets).
2. Delete `.github/workflows/brew.yml` (P0-08: upstream Homebrew bump with missing BREW_TOKEN).
3. .github/workflows/cd.yml: replace the whole file with exactly this content (P0-09; drops the workflow_dispatch trigger, which had no tag for gh-release):

name: CD

on:
  push:
    tags:
      - "*"

permissions:
  contents: write

jobs:
  release:
    runs-on: ubuntu-latest
    env:
      RUSTUP_TOOLCHAIN: stable
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: x86_64-unknown-linux-musl

      - name: Restore cargo cache
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: cd-musl

      # gpgsm: needed by the x509 signing e2e test
      - name: Install musl and commit-signing tools
        run: sudo apt-get update && sudo apt-get install -y musl-tools gpgsm

      - name: Run tests
        run: cargo test --workspace --locked

      - name: Build Release Linux
        env:
          GITUI_RELEASE: 1
        run: make release-linux-musl

      - name: Extract release notes
        id: release_notes
        uses: ffurrer2/extract-release-notes@v2

      - name: Release
        uses: softprops/action-gh-release@v2
        with:
          body: ${{ steps.release_notes.outputs.release_notes }}
          prerelease: ${{ contains(github.ref, '-') }}
          files: |
            ./release/*.tar.gz

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && test ! -e .github/workflows/nightly.yml && test ! -e .github/workflows/brew.yml && { ! python3 -c 'import yaml' 2>/dev/null || python3 -c 'import yaml; yaml.safe_load(open(".github/workflows/cd.yml"))'; } && ! grep -qE 'macos|windows|ubuntu-22\.04|homebrew|BREW_TOKEN|armkeil|workflow_dispatch|apt-get -qq' .github/workflows/cd.yml && grep -qF 'run: make release-linux-musl' .github/workflows/cd.yml && grep -qF 'sudo apt-get update && sudo apt-get install -y musl-tools gpgsm' .github/workflows/cd.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2C: Workspace Manifests and Dependabot Cadence

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2C: Add invalidstring to the workspace members, give every member crate rust-version = "1.88", and move dependabot to a weekly cadence (P2-01).

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - asyncgit/Cargo.toml
  - filetreelist/Cargo.toml
  - git2-hooks/Cargo.toml
  - git2-testing/Cargo.toml
  - scopetime/Cargo.toml
  - invalidstring/Cargo.toml
  - .github/dependabot.yml
READ_ONLY_REFS:
  - Cargo.toml:1-24 ([package] rust-version = "1.88" at :7; [workspace] members at :17-24)
  - asyncgit/Cargo.toml:39 (invalidstring is already a dev-dependency path crate)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No dependency changes. These are mechanical manifest edits, which is why this step lists more than 3 files.

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. Cargo.toml [workspace] members: anchor `  "git2-testing",` → insert `  "invalidstring",` on the next line, so the list reads asyncgit, filetreelist, git2-hooks, git2-testing, invalidstring, scopetime (alphabetical).
2. Each of asyncgit/Cargo.toml, filetreelist/Cargo.toml, git2-hooks/Cargo.toml, git2-testing/Cargo.toml, scopetime/Cargo.toml, invalidstring/Cargo.toml: anchor `edition = "2021"` in [package] → insert `rust-version = "1.88"` on the line directly after it.
3. .github/dependabot.yml: `    interval: daily` → `    interval: weekly`.
4. Cargo.lock: if `cargo build` rewrites it after adding the member, keep that change; no other lockfile edits.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && grep -qE '^  "invalidstring",$' Cargo.toml && for f in asyncgit filetreelist git2-hooks git2-testing scopetime invalidstring; do grep -qE '^rust-version = "1\.88"$' $f/Cargo.toml || exit 1; done && grep -qE '^    interval: weekly$' .github/dependabot.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2D: `deny.toml` for cargo-deny 0.20

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2D: Migrate deny.toml to cargo-deny 0.20 syntax, prune stale skip-tree entries and add [graph]/[sources], so `cargo deny check bans licenses sources` passes.

[SCOPE_LOCK]
ALLOWED_FILES:
  - deny.toml
READ_ONLY_REFS:
  - deny.toml:1-63 (current file)
  - AUDIT_REPORT.md:94,97 (P0-14, P2-02)
  - Cargo.lock (single-version crates on HEAD: unicode-truncate 2.0.1, redox_syscall 0.5.8, sha1-checked 0.10.0 → their skip-tree entries are stale)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't add advisory ignores. Keep the existing RUSTSEC-2025-0141 ignore and the license allow list unchanged.

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. [advisories]: delete the line `version = 2`. Keep the `ignore = [...]` entry for RUSTSEC-2025-0141 as is.
2. [bans] skip-tree: change every `{ name = "<crate>" }` to `{ crate = "<crate>" }`, keeping each entry's comment.
3. [bans] skip-tree: delete the entries (and their comment lines) for `unicode-truncate`, `redox_syscall` and `sha1-checked`. Remaining entries: windows-sys, unicode-width, thiserror, windows-core, hashbrown, getrandom, rustix.
4. Add at the top of the file, before [licenses]:

[graph]
targets = ["x86_64-unknown-linux-gnu", "x86_64-unknown-linux-musl"]

5. Add at the end of the file:

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]

6. Run `cargo deny check bans licenses sources`. If bans reports a duplicate that a removed skip-tree entry covered, or a new duplicate, add a `{ crate = "<name>" }` skip-tree entry for it with a `# currently needed due to:` comment naming the two dependents from `cargo tree -i <name>`. Report every entry added this way in your summary.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo deny check bans licenses sources && ! grep -qE '^version = 2$' deny.toml && ! grep -qE '\{ name = "' deny.toml && ! grep -qE '"(unicode-truncate|redox_syscall|sha1-checked)"' deny.toml && grep -qE '^unknown-git = "deny"$' deny.toml && grep -qE '^targets = \["x86_64-unknown-linux-gnu", "x86_64-unknown-linux-musl"\]$' deny.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2E: jiff Dependency, `build.rs` and `time_to_string`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2E: Add jiff 0.2 as a dependency and build-dependency, port build.rs and utils::time_to_string from chrono to jiff with identical output, and remove build.rs's panicking slice/unwrap paths.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - build.rs
  - src/components/utils/mod.rs
READ_ONLY_REFS:
  - build.rs:1-49 (whole file)
  - src/components/utils/mod.rs:1,29-45 (use line; fn time_to_string)
  - Cargo.toml:35,45-46,75-76 (chrono dep; itertools/log neighbours; [build-dependencies])
  - Cargo.lock (jiff 0.2.32 is already locked via gix-date and env_logger)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the `chrono` dependency lines in Cargo.toml (STEP 2G removes them; logitems.rs still uses chrono until STEP 2F). Keep the signature `pub fn time_to_string(secs: i64, short: bool) -> String`.

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. Cargo.toml [dependencies]: insert `jiff = "0.2"` on the line after `itertools = "0.14"` (alphabetical order for tombi).
2. Cargo.toml [build-dependencies]: insert `jiff = "0.2"` above the existing `chrono = ...` line.
3. Cargo.lock: run `cargo build --workspace` once without `--locked` to record the new edges. jiff must stay at 0.2.32: `grep -A1 '^name = "jiff"$' Cargo.lock` shows `version = "0.2.32"`. No other version changes.
4. build.rs: delete line 1 `use chrono::TimeZone;`.
5. build.rs get_git_hash: replace
	if let Ok(commit) = std::env::var("BUILD_GIT_COMMIT_ID") {
		return commit[..7].to_string();
	};
   with
	if let Ok(commit) = std::env::var("BUILD_GIT_COMMIT_ID") {
		return commit.chars().take(7).collect();
	};
   Why: `commit[..7]` panics on ids shorter than 7 bytes or with a multi-byte char at the boundary (P2-02).
6. build.rs get_git_hash: replace the final `panic!("Can not get git commit: {}", commit.unwrap_err());` with
	println!(
		"cargo:warning=can not get git commit: {}",
		commit.unwrap_err()
	);
	"unknown".into()
   Why: a source tarball without git must still build (P2-02).
7. build.rs main: replace the whole `let now = match ... ;` + `let build_date = now.date_naive();` (lines 28-34) with
	let build_date = std::env::var("SOURCE_DATE_EPOCH")
		.ok()
		.and_then(|val| val.parse::<i64>().ok())
		.and_then(|secs| jiff::Timestamp::from_second(secs).ok())
		.map_or_else(
			|| jiff::Zoned::now().date(),
			|ts| ts.to_zoned(jiff::tz::TimeZone::system()).date(),
		);
   `build_date` is a `jiff::civil::Date`; its Display prints `YYYY-MM-DD`, same as chrono's NaiveDate. An unparsable SOURCE_DATE_EPOCH now falls back to the current date instead of panicking (P2-02).
8. build.rs main: wrap the warning line so it only prints for nightly builds: replace `println!("cargo:warning=buildname '{build_name}'");` with
	if std::env::var("GITUI_RELEASE").is_err() {
		println!("cargo:warning=buildname '{build_name}'");
	}
9. src/components/utils/mod.rs: delete `use chrono::{DateTime, Local, Utc};`.
10. src/components/utils/mod.rs time_to_string: replace the body with
	let time = jiff::Timestamp::from_second(secs)
		.unwrap_or(jiff::Timestamp::UNIX_EPOCH)
		.to_zoned(jiff::tz::TimeZone::system());

	time.strftime(if short {
		"%Y-%m-%d"
	} else {
		"%Y-%m-%d %H:%M:%S"
	})
	.to_string()
   Why: chrono's `from_timestamp(..).unwrap_or_default()` fell back to the epoch too; output format is unchanged.
11. Tests: add at the end of src/components/utils/mod.rs (create `#[cfg(test)] mod tests { use super::*; ... }` if the file has none; otherwise append inside the existing one):
	#[test]
	fn time_to_string_formats_short_and_long() {
		let short = time_to_string(0, true);
		let long = time_to_string(0, false);
		assert_eq!(short.len(), 10);
		assert_eq!(long.len(), 19);
		assert!(long.starts_with(&short));
	}
	#[test]
	fn time_to_string_out_of_range_falls_back() {
		assert_eq!(time_to_string(i64::MAX, false), time_to_string(0, false));
	}

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo test -p gitui --locked time_to_string && grep -qE '^jiff = "0\.2"$' Cargo.toml && test "$(grep -cE '^jiff = "0\.2"$' Cargo.toml)" = 2 && grep -A1 '^name = "jiff"$' Cargo.lock | grep -qF 'version = "0.2.32"' && ! grep -qE '\bchrono\b' build.rs src/components/utils/mod.rs && ! grep -qF 'commit[..7]' build.rs && ! grep -qE '\bpanic!' build.rs && grep -qF 'jiff::Timestamp::from_second(secs)' src/components/utils/mod.rs && grep -qE '\bfn time_to_string_out_of_range_falls_back\b' src/components/utils/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2F: jiff in `LogEntry` and Its Callers

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2F: Store LogEntry.time as jiff::Zoned and pass `now: &jiff::Zoned` through CommitList and FileRevlogPopup, keeping the same "<1m ago" / "NNm ago" / "HH:MM:SS" / "YYYY-MM-DD" output.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/utils/logitems.rs
  - src/components/commitlist.rs
  - src/popups/file_revlog.rs
READ_ONLY_REFS:
  - src/components/utils/logitems.rs:1-78 (use line; LogEntry; From<CommitInfo>; LogEntry::time_to_string)
  - src/components/commitlist.rs:20,443-454,520-525,568-620 (use line; get_entry_to_add `now` param; e.time_to_string(now); get_text `let now = Local::now();` and the get_entry_to_add call)
  - src/popups/file_revlog.rs:21,266,277,384-387 (use line; get_rows; entry.time_to_string(now); draw)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change Cargo.toml (STEP 2E added jiff; STEP 2G drops chrono). Keep LogEntry's other fields and the output strings unchanged.

[PRE_GATE]
grep -qF 'jiff::Timestamp::from_second(secs)' src/components/utils/mod.rs

[MUTATION_SPEC]
1. logitems.rs: replace `use chrono::{DateTime, Duration, Local, Utc};` with `use jiff::{tz::TimeZone, Timestamp, Zoned};`.
2. logitems.rs LogEntry: `pub time: DateTime<Local>,` → `pub time: Zoned,`.
3. logitems.rs From<CommitInfo>: replace the whole `let time = { ... };` block with
		let time = Timestamp::from_second(c.time)
			.unwrap_or_else(|_| {
				log::error!("error reading commit date: {hash_short} - timestamp: {}",c.time);
				Timestamp::UNIX_EPOCH
			})
			.to_zoned(TimeZone::system());
4. logitems.rs LogEntry::time_to_string: signature → `pub fn time_to_string(&self, now: &Zoned) -> String`, body →
		let delta = now.timestamp().as_second()
			- self.time.timestamp().as_second();
		if delta < 30 * 60 {
			let delta_str = if delta < 60 {
				"<1m ago".to_string()
			} else {
				format!("{:0>2}m ago", delta / 60)
			};
			format!("{delta_str: <10}")
		} else if self.time.date() == now.date() {
			self.time.strftime("%T  ").to_string()
		} else {
			self.time.strftime("%Y-%m-%d").to_string()
		}
   Why: same thresholds as the chrono version; negative deltas (commit dates in the future) still print "<1m ago".
5. Tests: append to logitems.rs (inside `#[cfg(test)] mod tests` with `use super::*;`, creating it if absent). Build entries with a helper:
	fn entry_at(secs: i64) -> LogEntry {
		LogEntry::from(CommitInfo {
			message: "msg".into(),
			time: secs,
			author: "testuser".into(),
			id: CommitId::default(),
		})
	}
	#[test]
	fn time_to_string_recent() {
		let e = entry_at(1_000_000);
		let now = Timestamp::from_second(1_000_030).unwrap().to_zoned(TimeZone::UTC);
		assert_eq!(e.time_to_string(&now), "<1m ago   ");
		let now = Timestamp::from_second(1_000_000 + 5 * 60).unwrap().to_zoned(TimeZone::UTC);
		assert_eq!(e.time_to_string(&now), "05m ago   ");
	}
	#[test]
	fn time_to_string_old_is_date() {
		let e = entry_at(0);
		let now = Timestamp::from_second(400 * 86_400).unwrap().to_zoned(TimeZone::system());
		assert_eq!(e.time_to_string(&now), e.time.strftime("%Y-%m-%d").to_string());
	}
   `CommitInfo` (asyncgit/src/sync/commits_info.rs:116-125) has exactly message, time, author, id; `CommitId::default()` is what commitlist.rs:958 uses in its tests. Add `use asyncgit::sync::{CommitId, CommitInfo};` only if the file's top-level import isn't visible through `use super::*;`.
6. commitlist.rs: replace `use chrono::{DateTime, Local};` with `use jiff::Zoned;`.
7. commitlist.rs get_entry_to_add: param `now: DateTime<Local>,` → `now: &Zoned,`. The call `e.time_to_string(now)` stays as written (now is already a reference).
8. commitlist.rs get_text: `let now = Local::now();` → `let now = Zoned::now();`, and in the get_entry_to_add call change the argument `now,` → `&now,`.
9. file_revlog.rs: replace `use chrono::{DateTime, Local};` with `use jiff::Zoned;`.
10. file_revlog.rs: `fn get_rows(&self, now: DateTime<Local>) -> Vec<Row<'_>>` → `fn get_rows(&self, now: &Zoned) -> Vec<Row<'_>>`; `entry.time_to_string(now)` stays.
11. file_revlog.rs draw: `let now = Local::now();` → `let now = Zoned::now();`; `let rows = self.get_rows(now);` → `let rows = self.get_rows(&now);`.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo test -p gitui --locked time_to_string && ! grep -qE '\bchrono\b' src/components/utils/logitems.rs src/components/commitlist.rs src/popups/file_revlog.rs && grep -qP '^\tpub time: Zoned,$' src/components/utils/logitems.rs && grep -qF 'pub fn time_to_string(&self, now: &Zoned) -> String' src/components/utils/logitems.rs && grep -qF 'let now = Zoned::now();' src/components/commitlist.rs && grep -qF 'let rows = self.get_rows(&now);' src/popups/file_revlog.rs && grep -qE '\bfn time_to_string_recent\b' src/components/utils/logitems.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2G: Drop `chrono`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2G: Remove chrono from Cargo.toml and Cargo.lock now that no code uses it, clearing RUSTSEC-2026-0543.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
READ_ONLY_REFS:
  - Cargo.toml:35,75-77 (chrono dependency and build-dependency lines)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No other dependency changes.

[PRE_GATE]
! grep -rqE '\bchrono::|use chrono\b' --include=*.rs src build.rs asyncgit filetreelist git2-hooks git2-testing scopetime invalidstring

[MUTATION_SPEC]
1. Cargo.toml [dependencies]: delete `chrono = { version = "0.4", default-features = false, features = ["clock"] }`.
2. Cargo.toml [build-dependencies]: delete the same `chrono = ...` line; `jiff = "0.2"` stays.
3. Cargo.lock: run `cargo build --workspace` once without `--locked` so chrono (and anything only it pulled in, such as iana-time-zone) leaves the lockfile. No other version changes.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo deny check bans licenses sources && ! grep -qE '^chrono = ' Cargo.toml && ! grep -qE '^name = "chrono"$' Cargo.lock

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2H: Lockfile Advisory Updates

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2H: Update libz-sys, ratatui-core (lru), faster-hex (heapless), rustix and rand past their advisories, and turn off serial_test's default features (drops futures-util/pin-utils, updates scc), so `cargo deny check` passes in full.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.lock
  - asyncgit/Cargo.toml
READ_ONLY_REFS:
  - AUDIT_REPORT.md:79-90 (P0-10, P0-12, P0-13 advisory table)
  - asyncgit/Cargo.toml:37-41 ([dev-dependencies] serial_test = "3.3")
  - asyncgit/src/revlog.rs:332, asyncgit/src/sync/sign.rs:414, asyncgit/src/sync/cred.rs:206 (only sync `#[serial]` is used; no async tests)
  - Patched ranges (local RustSec DB): libz-sys >= 1.1.33; lru >= 0.18.2; faster-hex >= 0.10.1; heapless >= 0.9.4; rustix 1.x >= 1.1.6; rand 0.8.x >= 0.8.6; scc >= 3.8.4; pin-utils has no fix (must leave the tree).
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No deny.toml ignores. No changes to root Cargo.toml version requirements. MSRV stays 1.88: an update whose crate needs a newer rust-version is not allowed.

[PRE_GATE]
! grep -qE '^name = "chrono"$' Cargo.lock

[MUTATION_SPEC]
1. asyncgit/Cargo.toml [dev-dependencies]: `serial_test = "3.3"` → `serial_test = { version = "3.3", default-features = false }`.
2. Cargo.lock: run exactly
	cargo update -p libz-sys -p ratatui-core -p faster-hex -p rustix@1.1.4 -p rand@0.8.5 -p serial_test
3. Check the result with `cargo deny check advisories`. If it still reports lru, heapless or scc, run `cargo tree -i <crate>` and report `Blocked` with that output (fixing them would need a semver-major bump of a direct dependency, which is outside this step).
4. Run `cargo +1.88 check --workspace --locked` if the 1.88 toolchain is installed in your environment; if it isn't installed, say so in your report. An MSRV failure means `Blocked` with the crate name.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo deny check && grep -qF 'serial_test = { version = "3.3", default-features = false }' asyncgit/Cargo.toml && ! grep -qE '^name = "pin-utils"$' Cargo.lock && ! grep -A1 -E '^name = "libz-sys"$' Cargo.lock | grep -qE 'version = "1\.1\.(2[0-9]|3[0-2])"'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 2I: `Makefile` Matches Linux CI

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 2I: Rewrite the Makefile to the Linux-only targets CI and release use (fmt --all, clippy --all-targets -D warnings, cargo test --workspace without nextest) and delete the ARM-only .cargo/config.toml.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Makefile
  - .cargo/config.toml (DELETE)
READ_ONLY_REFS:
  - Makefile:1-128 (current file)
  - .cargo/config.toml:1-8 (only ARM cross linkers)
  - .github/workflows/cd.yml (calls `make release-linux-musl`, which must keep working)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. Makefile: replace the whole file with exactly this content (recipe lines start with one TAB):

.PHONY: profile run-timing debug build-release release-linux-musl build-linux-musl-debug build-linux-musl-release test test-linux-musl fmt clippy check deny sort install install-timing licenses clean

ARGS=-l
# ARGS=-l -d ~/code/extern/kubernetes
# ARGS=-l -w ~/code/git-bare-test

profile:
	CARGO_PROFILE_RELEASE_DEBUG=true cargo flamegraph --features timing -- ${ARGS}

run-timing:
	cargo run --features=timing --release -- ${ARGS}

debug:
	RUST_BACKTRACE=true cargo run --features=timing -- ${ARGS}

build-release:
	cargo build --release --locked

release-linux-musl: build-linux-musl-release
	strip target/x86_64-unknown-linux-musl/release/gitui
	mkdir -p release
	tar -C ./target/x86_64-unknown-linux-musl/release/ -czvf ./release/gitui-linux-x86_64.tar.gz ./gitui

build-linux-musl-debug:
	cargo build --target=x86_64-unknown-linux-musl

build-linux-musl-release:
	cargo build --release --target=x86_64-unknown-linux-musl --locked

test:
	cargo test --workspace --locked

test-linux-musl:
	cargo test --workspace --target=x86_64-unknown-linux-musl --locked

fmt:
	cargo fmt --all -- --check

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

check: fmt clippy test sort deny

deny:
	cargo deny check

sort:
	tombi format --check

install:
	cargo install --path "." --offline --locked

install-timing:
	cargo install --features=timing --path "." --offline --locked

licenses:
	cargo bundle-licenses --format toml --output THIRDPARTY.toml

clean:
	cargo clean

2. Delete `.cargo/config.toml` (and the `.cargo/` directory if it is then empty).

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && make -n test fmt clippy release-linux-musl >/dev/null && test ! -e .cargo/config.toml && ! grep -qE 'nextest|apple|aarch64|armv7|arm-unknown|arm-linux|wix|release-mac|release-win|--all-features' Makefile && grep -qE '^	cargo clippy --workspace --all-targets -- -D warnings$' Makefile && grep -qE '^	cargo fmt --all -- --check$' Makefile && grep -qE '^	cargo test --workspace --locked$' Makefile

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

## Phase 3: Green gate

Clippy errors and anchors below come from `docs/baseline/clippy.txt` (Rust 1.99.1, `--keep-going`). Every listed site is test-only code (inside `#[cfg(test)]`). Line numbers are from the baseline; if a line moved, find the quoted code.

**Per-crate clippy checks before a crate is fully clean** use `--message-format=short`, whose diagnostic lines start with `path:line:col:`. A step proves its own files are clean with `! cargo clippy -p <crate> --all-targets --message-format=short 2>&1 | grep -E '^<files>:'`, while other files in the crate may still have errors.

### STEP 2K: Linux-Only CI Workflow (re-queued 2A)

* **Recommended Command:** `/goal`

Re-queue of STEP 2A (deferred at start in Phase 2 because `ci.yml` was already dirty; the block is otherwise unchanged).

```text
[STEP_ID]
STEP 2K: Replace .github/workflows/ci.yml with a Linux-only workflow (stable + MSRV 1.88 build/test/clippy, musl build/test, fmt/tombi/cargo-deny lints) so CI stops running upstream-only jobs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
READ_ONLY_REFS:
  - AUDIT_REPORT.md:61-73 (P0-01..P0-06, P1-01, P2-01)
  - rust-toolchain.toml (pinned to channel = "1.99.1" by STEP 2J; the RUSTUP_TOOLCHAIN env var overrides it, which is how the stable and 1.88 matrix legs pick their toolchain; the lint job sets no RUSTUP_TOOLCHAIN so rustfmt matches the pin)
  - Makefile:55-62 (musl build targets; not used by the new workflow)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't edit Makefile, cd.yml, nightly.yml or brew.yml here (later steps).

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. .github/workflows/ci.yml: replace the whole file with exactly this content (2-space YAML indentation, LF line endings, trailing newline):

name: CI

on:
  push:
    branches: [master]
  pull_request:
    branches: [master]

env:
  CARGO_TERM_COLOR: always

jobs:
  build:
    name: Build (${{ matrix.rust }})
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        rust: [stable, "1.88"]
    env:
      RUSTUP_TOOLCHAIN: ${{ matrix.rust }}
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: dtolnay/rust-toolchain@master
        with:
          toolchain: ${{ matrix.rust }}
          components: clippy

      - name: Restore cargo cache
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: ci-${{ matrix.rust }}

      # gpgsm: needed by the x509 signing e2e test
      - name: Install commit-signing tools
        run: sudo apt-get update && sudo apt-get install -y gpgsm

      - name: Build Debug
        run: cargo build --workspace --locked

      - name: Run tests
        run: cargo test --workspace --locked

      - name: Run clippy
        run: cargo clippy --workspace --all-targets -- -D warnings

      - name: Build Release
        run: cargo build --release --locked

      - name: Binary Size
        run: ls -l ./target/release/gitui

  build-linux-musl:
    name: Build musl
    runs-on: ubuntu-latest
    env:
      RUSTUP_TOOLCHAIN: stable
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: x86_64-unknown-linux-musl

      - name: Restore cargo cache
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: ci-musl

      # gpgsm: needed by the x509 signing e2e test
      - name: Install musl and commit-signing tools
        run: sudo apt-get update && sudo apt-get install -y musl-tools gpgsm

      - name: Build Debug
        run: |
          cargo build --target x86_64-unknown-linux-musl --locked
          ./target/x86_64-unknown-linux-musl/debug/gitui --version

      - name: Build Release
        run: |
          cargo build --release --target x86_64-unknown-linux-musl --locked
          ./target/x86_64-unknown-linux-musl/release/gitui --version
          ls -l ./target/x86_64-unknown-linux-musl/release/gitui

      - name: Run tests
        run: cargo test --workspace --target x86_64-unknown-linux-musl --locked

  linting:
    name: Lints
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      # no RUSTUP_TOOLCHAIN here: rustfmt must match rust-toolchain.toml
      - name: Install Rust
        uses: dtolnay/rust-toolchain@1.99.1
        with:
          components: rustfmt

      - name: Restore cargo cache
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: ci-lint

      - name: rustfmt
        run: cargo fmt --all -- --check

      - name: tombi install
        uses: tombi-toml/setup-tombi@v1
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          version: '0.9.0'

      - name: tombi check
        run: tombi format --check

      - name: cargo-deny install
        uses: taiki-e/install-action@v2
        with:
          tool: cargo-deny@0.20.2

      - name: cargo-deny checks
        run: cargo deny check

   Why: removes the daily cron (P0-01), non-Linux/nightly legs (P0-02), `make clippy` (P0-03), the broken musl matrix/apt/target/install steps (P0-04), the five upstream-only jobs (P0-05), fmt without --all (P0-06), the unpinned source-built cargo-deny (P1-01), and the cache-key / `rustup override` drift (P2-01). The clippy and deny steps will stay red in CI until Phases 2–3 land; that is expected.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && { ! python3 -c 'import yaml' 2>/dev/null || python3 -c 'import yaml; yaml.safe_load(open(".github/workflows/ci.yml"))'; } && ! grep -qE '^[[:space:]]+schedule:' .github/workflows/ci.yml && ! grep -qE 'macos-latest|windows-latest|nightly|armkeil|actions-rs/|rustup override|make clippy' .github/workflows/ci.yml && grep -qE 'rust: \[stable, "1\.88"\]' .github/workflows/ci.yml && grep -qF 'cargo clippy --workspace --all-targets -- -D warnings' .github/workflows/ci.yml && grep -qF 'cargo fmt --all -- --check' .github/workflows/ci.yml && grep -qF 'tool: cargo-deny@0.20.2' .github/workflows/ci.yml && grep -qF 'uses: dtolnay/rust-toolchain@1.99.1' .github/workflows/ci.yml && grep -qF 'sudo apt-get update && sudo apt-get install -y musl-tools gpgsm' .github/workflows/ci.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3A: `deny.toml` Advisory Scope and Dead Skip-Tree Entries

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3A: Make cargo-deny fail on transitive unsound advisories, add the reviewed heapless ignores, and drop the two skip-tree entries that match nothing, so `cargo deny check` passes with no unmatched-skip-root warnings.

[SCOPE_LOCK]
ALLOWED_FILES:
  - deny.toml
READ_ONLY_REFS:
  - deny.toml:17-21 ([advisories] with the RUSTSEC-2025-0141 ignore), deny.toml:26-28 (windows-sys entry + its 2 comment lines), deny.toml:36-39 (windows-core entry + its 3 comment lines)
  - heapless 0.8.0 reaches the build only through faster-hex 0.10.1 (`[target.'cfg(not(feature = "alloc"))'.dependencies.heapless]`); gix-hash 0.25.1 enables faster-hex `std` (implies `alloc`), so faster-hex never calls heapless. Advisories RUSTSEC-2026-0574 through RUSTSEC-2026-0582 (unsound, patched >= 0.9.4). Decision (Phase 2 review): reviewed ignore (BUG-0060).
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change [licenses], [graph], [sources] or the other skip-tree entries.

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. deny.toml [advisories]: add the line `unsound = "all"` directly above `ignore = [`. Why: cargo-deny's default unsound scope let heapless through on a transitive path (BUG-0060).
2. deny.toml [advisories] ignore: after the RUSTSEC-2025-0141 entry, add one entry per advisory RUSTSEC-2026-0574, -0575, -0576, -0577, -0578, -0579, -0580, -0581, -0582, each exactly in this form (id changes per line):
  { id = "RUSTSEC-2026-0574", reason = "heapless 0.8 via faster-hex 0.10; unreachable because gix-hash enables faster-hex std/alloc (BUG-0060)" },
   Put a comment line `# heapless 0.8.0: compiled but unused, see BUG-0060` above the first of them.
3. deny.toml [bans] skip-tree: delete `{ crate = "windows-sys" },` and its two comment lines above it, and delete `{ crate = "windows-core" },` and its three comment lines above it. Why: STEP 2D's Linux-only [graph] targets left them matching nothing (TASK-0024).
4. Run `cargo deny check`. If it now reports any other unsound advisory, report `Blocked` with the advisory id and `cargo tree -i <crate>` output. Don't add ignores beyond item 2.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo deny check && ! cargo deny check 2>&1 | grep -qF 'unmatched-skip-root' && grep -qE '^unsound = "all"$' deny.toml && test "$(grep -cE 'RUSTSEC-2026-05(7[4-9]|8[0-2])' deny.toml)" = 9 && ! grep -qE '"windows-(sys|core)"' deny.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3B: Allow unwrap/expect/panic in Tests

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3B: Turn on clippy's in-test allowances for unwrap, expect and panic, clearing the 1,312 test-only unwrap/expect diagnostics; filetreelist becomes fully clippy-clean.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .clippy.toml
READ_ONLY_REFS:
  - .clippy.toml:1-2 (msrv = "1.88.0", cognitive-complexity-threshold = 18)
  - docs/baseline/clippy.txt (filetreelist's 64 errors are all unwrap in tests: filetreeitems.rs 52, filetree.rs 9, item.rs 3)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't add `#[allow]` attributes to source files; the crate-level `#![deny(clippy::unwrap_used, ...)]` lines stay as they are.

[PRE_GATE]
grep -qE '^channel = "1\.99\.1"$' rust-toolchain.toml

[MUTATION_SPEC]
1. .clippy.toml: append these three lines after the existing two:
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
   Why: production code keeps the unwrap/expect/panic deny; only `#[test]` functions and `#[cfg(test)]` code get the allowance (audit P0-15, BUG-0012).

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo clippy -p filetreelist --all-targets -- -D warnings && grep -qE '^allow-unwrap-in-tests = true$' .clippy.toml && grep -qE '^allow-expect-in-tests = true$' .clippy.toml && grep -qE '^allow-panic-in-tests = true$' .clippy.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3C: git2-hooks Clippy and Python Hook Tests

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3C: Fix git2-hooks' last clippy error and make both python hook tests run under python3, so git2-hooks is clippy-clean and test_pre_commit_fail_py really exercises its hook.

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/src/lib.rs
READ_ONLY_REFS:
  - git2-hooks/src/lib.rs:541 (`assert!(response.stderr.is_empty());`, clippy::assert_is_empty; `response.stderr` is a String)
  - git2-hooks/src/lib.rs:692-711 (test_pre_commit_py: unix hook starts `#!/usr/bin/env python`)
  - git2-hooks/src/lib.rs:713- (test_pre_commit_fail_py: same unix shebang; today it "passes" because `python` is missing and the hook exits 127)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the `#[cfg(windows)]` hook bodies (`python.exe`) unchanged. No production code changes.

[PRE_GATE]
grep -qE '^allow-unwrap-in-tests = true$' .clippy.toml

[MUTATION_SPEC]
1. lib.rs:541: `assert!(response.stderr.is_empty());` → `assert_eq!(response.stderr, "");`.
2. lib.rs test_pre_commit_py, `#[cfg(not(windows))]` hook: first line `#!/usr/bin/env python` → `#!/usr/bin/env python3`.
3. lib.rs test_pre_commit_fail_py, `#[cfg(not(windows))]` hook: same change, `#!/usr/bin/env python` → `#!/usr/bin/env python3`. Why: on hosts with only python3 the hook exited 127, so the "fail" test passed without running its hook (BUG-0059).

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo clippy -p git2-hooks --all-targets -- -D warnings && cargo test -p git2-hooks --locked && ! grep -qE 'b"#!/usr/bin/env python$' git2-hooks/src/lib.rs && test "$(grep -cE 'b"#!/usr/bin/env python3$' git2-hooks/src/lib.rs)" = 2 && grep -qF 'assert_eq!(response.stderr, "");' git2-hooks/src/lib.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3D: asyncgit Clippy — blame, commit, commit_details

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3D: Clear the clippy errors in asyncgit's blame.rs, commit.rs and commit_details.rs test code.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/blame.rs
  - asyncgit/src/sync/commit.rs
  - asyncgit/src/sync/commit_details.rs
READ_ONLY_REFS:
  - blame.rs:196 and :226 (`file.write(b"line 2\n")?;`, `file.write(b"line 3\n")?;`; clippy::unused_io_amount)
  - commit.rs:190-191 (`#[cfg(test)]` / `mod tests {`), commit.rs:209 (`walk.read(&mut items).unwrap();`; clippy::read_zero_byte_vec)
  - commit_details.rs:202 (`fn test_msg_linefeeds() -> Result<()> {`) and :212 (`fn test_commit_message_combine() -> Result<()> {`); clippy::unnecessary_wraps
  - asyncgit/src/sync/logwalker.rs (`LogWalker::read(&mut self, out: &mut Vec<CommitId>)` is LogWalker's own method, not `std::io::Read`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes; don't rename LogWalker::read.

[PRE_GATE]
grep -qE '^allow-unwrap-in-tests = true$' .clippy.toml

[MUTATION_SPEC]
1. blame.rs:196 and :226: `file.write(` → `file.write_all(` (both lines).
2. commit.rs: on the line directly above `mod tests {` (after `#[cfg(test)]`), add
	// LogWalker::read fills a Vec<CommitId>; it is not io::Read, so this nursery lint is a false positive here
	#[allow(clippy::read_zero_byte_vec)]
   This is a workaround-shaped change: it silences read_zero_byte_vec for this test module only. It hides nothing real, because no io::Read is used on an empty Vec in these tests.
3. commit_details.rs test_msg_linefeeds and test_commit_message_combine: drop `-> Result<()>` from each signature and delete each function's trailing `Ok(())` line. If `Result` is then unused in the tests module, remove it from that module's `use` line.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && ! cargo clippy -p asyncgit --all-targets --message-format=short 2>&1 | grep -E '^asyncgit/src/sync/(blame|commit|commit_details)\.rs:' && ! grep -qE 'file\.write\(b"line' asyncgit/src/sync/blame.rs && grep -qF '#[allow(clippy::read_zero_byte_vec)]' asyncgit/src/sync/commit.rs && ! grep -qE 'fn test_(msg_linefeeds|commit_message_combine)\(\) -> Result' asyncgit/src/sync/commit_details.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3E: asyncgit Clippy — logwalker, sync/mod, merge_commit

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3E: Clear the clippy errors in asyncgit's logwalker.rs, sync/mod.rs and branch/merge_commit.rs test code.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/logwalker.rs
  - asyncgit/src/sync/mod.rs
  - asyncgit/src/sync/branch/merge_commit.rs
READ_ONLY_REFS:
  - logwalker.rs:179-180 (`#[cfg(test)]` / `mod tests {`); read_zero_byte_vec at :214, :239, :273, :318, :365; logwalker.rs:328 (`let diff_contains_bar = ...`, clippy::similar_names vs an earlier binding)
  - sync/mod.rs:115-116 (`#[cfg(test)]` / `pub mod tests {`); read_zero_byte_vec at :265; sync/mod.rs:319-323 (`let parents = if let Ok(id) = get_head_repo(&repo) { vec![repo.find_commit(id.into()).unwrap()] } else { Vec::new() };`, clippy::option_if_let_else)
  - branch/merge_commit.rs:189 (`let commits = get_commit_ids(&clone2, 10);`, similar_names vs `commit1` at :124)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes.

[PRE_GATE]
grep -qF '#[allow(clippy::read_zero_byte_vec)]' asyncgit/src/sync/commit.rs

[MUTATION_SPEC]
1. logwalker.rs and sync/mod.rs: add the same two lines as STEP 3D directly above each file's tests module line (`mod tests {` / `pub mod tests {`):
	// LogWalker::read fills a Vec<CommitId>; it is not io::Read, so this nursery lint is a false positive here
	#[allow(clippy::read_zero_byte_vec)]
2. logwalker.rs:328: rename the binding the lint names (run clippy to see the "existing binding" note) by appending `_filter` to the newer binding, e.g. `diff_contains_bar` → `diff_contains_bar_filter`, and update its uses in that test.
3. sync/mod.rs:319-323: replace the if-let/else with
		let parents = get_head_repo(&repo).map_or_else(
			|_| Vec::new(),
			|id| vec![repo.find_commit(id.into()).unwrap()],
		);
4. branch/merge_commit.rs:189: rename `commits` → `commit_ids` in that test and update every later use in the same test.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && ! cargo clippy -p asyncgit --all-targets --message-format=short 2>&1 | grep -E '^asyncgit/src/sync/(logwalker|mod|branch/merge_commit)\.rs:' && grep -qF '#[allow(clippy::read_zero_byte_vec)]' asyncgit/src/sync/logwalker.rs && grep -qF '#[allow(clippy::read_zero_byte_vec)]' asyncgit/src/sync/mod.rs && grep -qF 'get_head_repo(&repo).map_or_else(' asyncgit/src/sync/mod.rs && grep -qE '\blet commit_ids = get_commit_ids\(&clone2, 10\);' asyncgit/src/sync/branch/merge_commit.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3F: asyncgit Clippy — merge_ff, commits_info, hooks

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3F: Clear the clippy errors in asyncgit's branch/merge_ff.rs, commits_info.rs and hooks.rs test code.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/branch/merge_ff.rs
  - asyncgit/src/sync/commits_info.rs
  - asyncgit/src/sync/hooks.rs
READ_ONLY_REFS:
  - branch/merge_ff.rs:139 (`let commits = get_commit_ids(&clone1, 10);`, similar_names)
  - commits_info.rs:341-342 (`const FOREIGN_HASH: &str =` after statements, clippy::items_after_statements)
  - hooks.rs:388-396 (`if let HookResult::NotOk(res) = res { ... } else { assert!(false); }`, clippy::assertions_on_constants)
  - hooks.rs:438 (`const HOOKS_DIR: &str = "my_hooks";` after statements)
  - hooks.rs:485 (`git2_hooks::PrePushRef::to_stdin(&[update.clone()]);`, clippy::cloned_ref_to_slice_refs)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes.

[PRE_GATE]
grep -qF 'get_head_repo(&repo).map_or_else(' asyncgit/src/sync/mod.rs

[MUTATION_SPEC]
1. branch/merge_ff.rs:139: rename `commits` → `commit_ids` in that test and update every later use in the same test.
2. commits_info.rs: move the `const FOREIGN_HASH: &str = "d6d7d55cb6e4ba7301d6a11a657aab4211e5777e";` declaration to be the first statement of its test function.
3. hooks.rs:395: `assert!(false);` → `unreachable!("expected HookResult::NotOk");`.
4. hooks.rs:438: move `const HOOKS_DIR: &str = "my_hooks";` to be the first statement of its test function.
5. hooks.rs:485: `&[update.clone()]` → `std::slice::from_ref(&update)`.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && ! cargo clippy -p asyncgit --all-targets --message-format=short 2>&1 | grep -E '^asyncgit/src/sync/(branch/merge_ff|commits_info|hooks)\.rs:' && grep -qE '\blet commit_ids = get_commit_ids\(&clone1, 10\);' asyncgit/src/sync/branch/merge_ff.rs && ! grep -qF 'assert!(false)' asyncgit/src/sync/hooks.rs && grep -qF 'std::slice::from_ref(&update)' asyncgit/src/sync/hooks.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3G: asyncgit Clippy — cred, sign, stash

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3G: Clear the clippy errors in asyncgit's cred.rs, sign.rs and stash.rs test code.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/cred.rs
  - asyncgit/src/sync/sign.rs
  - asyncgit/src/sync/stash.rs
READ_ONLY_REFS:
  - cred.rs:308 and :361 (bare `#[should_panic]` on test_error_if_no_remote_when_trying_to_retrieve_if_need_username_password and test_error_if_no_remote_when_trying_to_extract_username_password; clippy::should_panic_without_expect)
  - sign.rs:695 (`.map(|field| field.to_string())`, clippy::redundant_closure_for_method_calls)
  - sign.rs:710-718 and :884-892 (`fn tool_available(...)` ending `.status().map(|s| s.success()).unwrap_or(false)`, clippy::map_unwrap_or)
  - stash.rs:149 (`assert!(get_stashes(repo_path).unwrap().is_empty());`, assert_is_empty; get_stashes returns Result<Vec<CommitId>>)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes. Don't touch the GNUPGHOME / SSH_AUTH_SOCK env handling in sign.rs (STEP 3I).

[PRE_GATE]
grep -qF 'std::slice::from_ref(&update)' asyncgit/src/sync/hooks.rs

[MUTATION_SPEC]
1. cred.rs:308 and :361: give each `#[should_panic]` the panic message it expects: run each test, read the panic message the code under test produces (`cargo test -p asyncgit --lib <test_name> -- --nocapture`), and write `#[should_panic(expected = "<a distinctive substring of that message>")]`.
2. sign.rs:695: `.map(|field| field.to_string())` → `.map(ToString::to_string)`.
3. sign.rs both `tool_available` functions: `.status()\n.map(|s| s.success())\n.unwrap_or(false)` → `.status()\n.is_ok_and(|s| s.success())`.
4. stash.rs:149: `assert!(get_stashes(repo_path).unwrap().is_empty());` → `assert_eq!(get_stashes(repo_path).unwrap(), Vec::new());`.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && ! cargo clippy -p asyncgit --all-targets --message-format=short 2>&1 | grep -E '^asyncgit/src/sync/(cred|sign|stash)\.rs:' && test "$(grep -cF '#[should_panic(expected = ' asyncgit/src/sync/cred.rs)" = 2 && ! grep -qE '^\s*#\[should_panic\]$' asyncgit/src/sync/cred.rs && test "$(grep -cF '.is_ok_and(|s| s.success())' asyncgit/src/sync/sign.rs)" = 2 && grep -qF '.map(ToString::to_string)' asyncgit/src/sync/sign.rs && grep -qF 'assert_eq!(get_stashes(repo_path).unwrap(), Vec::new());' asyncgit/src/sync/stash.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3H: asyncgit Clippy — remotes push and tags

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3H: Clear the last asyncgit clippy errors (remotes/push.rs, remotes/tags.rs) so `cargo clippy -p asyncgit --all-targets -- -D warnings` passes.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/remotes/push.rs
  - asyncgit/src/sync/remotes/tags.rs
READ_ONLY_REFS:
  - remotes/push.rs:300-301 (`#[test]` / `fn test_force_push_rewrites_history() {`, 109 lines; clippy::too_many_lines, limit 100)
  - remotes/tags.rs:294, :326, :366 (`assert!(tags_missing.is_empty());`; tags_missing is Vec<String>)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes.

[PRE_GATE]
grep -qF '.map(ToString::to_string)' asyncgit/src/sync/sign.rs

[MUTATION_SPEC]
1. remotes/push.rs: on the line between `#[test]` and `fn test_force_push_rewrites_history() {`, add
	#[allow(clippy::too_many_lines)] // one end-to-end two-clone scenario; splitting it hides the sequence
   This is workaround-shaped: it silences too_many_lines for this single test only.
2. remotes/tags.rs: each `assert!(tags_missing.is_empty());` (3 sites) → `assert_eq!(tags_missing, Vec::<String>::new());`.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo clippy -p asyncgit --all-targets -- -D warnings && grep -qF '#[allow(clippy::too_many_lines)]' asyncgit/src/sync/remotes/push.rs && test "$(grep -cF 'assert_eq!(tags_missing, Vec::<String>::new());' asyncgit/src/sync/remotes/tags.rs)" = 3

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3I: Stop Tests Mutating `GIT_DIR` / Leaking `GNUPGHOME`

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 3I: Run the GIT_DIR test in a child process so it no longer sets GIT_DIR for the whole test binary (the flaky test_commit race), and restore GNUPGHOME through a Drop guard in the two gpg e2e tests.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/revlog.rs
  - asyncgit/src/sync/sign.rs
READ_ONLY_REFS:
  - revlog.rs:372-403 (`#[test] #[serial] fn test_env_variables()`: `std::env::set_var("GIT_DIR", git_dir);` … `std::env::remove_var("GIT_DIR");` … `assert_eq!(result.unwrap(), ());`)
  - revlog.rs:325-340 (tests module imports: serial, TempDir, repo_init, RepoPath, AsyncLog, AsyncLogResult)
  - sign.rs:704 test_x509_sign_and_verify_e2e: `std::env::set_var("GNUPGHOME", home);` at :755, `std::env::remove_var("GNUPGHOME");` at :870
  - sign.rs:879 test_openpgp_sign_and_verify_e2e: set at :907, remove at :991
  - Root cause (BUG-0014): `#[serial]` only orders tests that also carry `#[serial]`. While test_env_variables runs, GIT_DIR is set for every concurrently running test, so their `Repository::open_ext` calls can open the wrong repo (baseline: sync::commit::tests::test_commit saw (0, 0) instead of (1, 0) once).
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes. Don't change the SSH_AUTH_SOCK handling in test_ssh_sign_and_verify_e2e.

[PRE_GATE]
grep -qF '#[allow(clippy::too_many_lines)]' asyncgit/src/sync/remotes/push.rs

[MUTATION_SPEC]
1. revlog.rs test_env_variables: keep its body, but make it run in a child copy of the test binary with GIT_DIR set only there. New shape:
	#[test]
	fn test_env_variables() {
		const CHILD: &str = "ASYNCGIT_TEST_ENV_VARIABLES_CHILD";
		if std::env::var_os(CHILD).is_none() {
			let (_td, repo) = repo_init().unwrap();
			let status = std::process::Command::new(
				std::env::current_exe().unwrap(),
			)
			.args(["--exact", "revlog::tests::test_env_variables"])
			.env(CHILD, "1")
			.env("GIT_DIR", repo.path())
			.status()
			.unwrap();
			assert!(status.success(), "child test failed: {status}");
			return;
		}
		// child process: GIT_DIR was set by the parent for this process only
		<existing body from `let (tx_git, _rx_git) = unbounded();` through `assert_eq!(result.unwrap(), ());`, minus the set_var/remove_var lines and minus the parent's repo_init/git_dir lines>
	}
   Remove `#[serial]` from it. Remove the `std::env::set_var("GIT_DIR", git_dir);` and `std::env::remove_var("GIT_DIR");` lines. If `serial` is then unused in revlog.rs's tests module, remove `use serial_test::serial;`.
2. sign.rs tests module: add a restore guard
	struct EnvRestore(&'static str, Option<std::ffi::OsString>);
	impl EnvRestore {
		fn set(key: &'static str, value: &std::path::Path) -> Self {
			let old = std::env::var_os(key);
			std::env::set_var(key, value);
			Self(key, old)
		}
	}
	impl Drop for EnvRestore {
		fn drop(&mut self) {
			match self.1.take() {
				Some(v) => std::env::set_var(self.0, v),
				None => std::env::remove_var(self.0),
			}
		}
	}
3. sign.rs both gpg e2e tests: replace `std::env::set_var("GNUPGHOME", home);` with `let _gnupghome = EnvRestore::set("GNUPGHOME", home);` and delete the matching `std::env::remove_var("GNUPGHOME");`. Why: a failing assert used to leave GNUPGHOME pointing at a deleted temp dir for the rest of the run. Both tests stay `#[serial]`.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo clippy -p asyncgit --all-targets -- -D warnings && cargo test -p asyncgit --locked && ! grep -qF 'set_var("GIT_DIR"' asyncgit/src/revlog.rs && grep -qF 'ASYNCGIT_TEST_ENV_VARIABLES_CHILD' asyncgit/src/revlog.rs && grep -qF '.env("GIT_DIR", repo.path())' asyncgit/src/revlog.rs && ! grep -qF 'set_var("GNUPGHOME"' asyncgit/src/sync/sign.rs && test "$(grep -cF 'EnvRestore::set("GNUPGHOME", home)' asyncgit/src/sync/sign.rs)" = 2 && grep -qF 'impl Drop for EnvRestore' asyncgit/src/sync/sign.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3J: gitui Clippy — app, options, diff

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3J: Clear the clippy errors in gitui's app.rs, options.rs and components/diff.rs test code.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/options.rs
  - src/components/diff.rs
READ_ONLY_REFS:
  - src/app.rs:141-143 (test_env helper: `theme: Default::default(),`, `key_config: Default::default(),`, `repo: RefCell::new(RepoPath::Path(Default::default())),`; clippy::default_trait_access)
  - src/options.rs:40-41 (`repo: RefCell::new(RepoPath::Path(Default::default())),`, `data: Default::default(),`)
  - src/components/diff.rs:979 (`position: Default::default(),` in a DiffLine literal)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes.

[PRE_GATE]
grep -qE '^allow-unwrap-in-tests = true$' .clippy.toml

[MUTATION_SPEC]
1. Replace each `Default::default()` at the listed lines with the concrete type's `default()`, using the type clippy names in its message: app.rs:141 and :142 → `Rc::default()`, app.rs:143 → `PathBuf::default()`; options.rs:40 → `PathBuf::default()`, options.rs:41 → `OptionsData::default()`; diff.rs:979 → `DiffLinePosition::default()`. Add a `use` for any of these types the test module doesn't already import (`std::rc::Rc`, `std::path::PathBuf`, and the crate paths clippy prints).

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && ! cargo clippy -p gitui --all-targets --message-format=short 2>&1 | grep -E '^src/(app|options|components/diff)\.rs:' && grep -qF 'OptionsData::default()' src/options.rs && grep -qF 'DiffLinePosition::default()' src/components/diff.rs && grep -qF 'PathBuf::default()' src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3K: gitui Clippy — reflow, key_config; Full Gate Green

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 3K: Clear the last gitui clippy errors (ui/reflow.rs, keys/key_config.rs) so the full workspace gate (clippy --all-targets -D warnings + cargo test --workspace) passes.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/reflow.rs
  - src/keys/key_config.rs
READ_ONLY_REFS:
  - src/ui/reflow.rs:239 (`#[cfg(test)]`), the test-only `enum Composer` ending at :247 (`LineTruncator,`), `fn run_composer(which: Composer, ...)` at :249-251 (clippy::needless_pass_by_value), `let style = Default::default();` at :254, `width as u16` at :288, :293, :326, :329, :356, :361, :364 (clippy::cast_possible_truncation; `width` is usize)
  - src/keys/key_config.rs:148-149 (`#[test]` / `fn test_symbolic_links() {`, 102 lines; too_many_lines)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes.

[PRE_GATE]
grep -qF 'OptionsData::default()' src/options.rs && grep -qF 'impl Drop for EnvRestore' asyncgit/src/sync/sign.rs && grep -qF 'assert_eq!(response.stderr, "");' git2-hooks/src/lib.rs

[MUTATION_SPEC]
1. reflow.rs: add `#[derive(Clone, Copy)]` on the line above the test-only `enum Composer {`.
2. reflow.rs:254: `let style = Default::default();` → `let style = Style::default();` (add `use ratatui::style::Style;` to the tests module if it isn't imported).
3. reflow.rs: every `width as u16` in the tests module → `u16::try_from(width).unwrap()`.
4. key_config.rs: on the line between `#[test]` and `fn test_symbolic_links() {`, add
	#[allow(clippy::too_many_lines)] // one end-to-end symlinked-config scenario
   This is workaround-shaped: it silences too_many_lines for this single test only.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'width as u16' src/ui/reflow.rs && grep -qF 'u16::try_from(width).unwrap()' src/ui/reflow.rs && grep -qF '#[allow(clippy::too_many_lines)]' src/keys/key_config.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3L: Stop Tests Mutating `GIT_DIR` / Leaking `GNUPGHOME`

* **Recommended Command:** `/boost`

Re-queue of STEP 3I (deferred in Phase 3: the agent image had no gpg/gpgsm/ssh-keygen, so asyncgit's signing e2e tests failed in the container; the image now installs them, see User Step: IMAGE). Block otherwise unchanged.

```text
[STEP_ID]
STEP 3L: Run the GIT_DIR test in a child process so it no longer sets GIT_DIR for the whole test binary (the flaky test_commit race), and restore GNUPGHOME through a Drop guard in the two gpg e2e tests.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/revlog.rs
  - asyncgit/src/sync/sign.rs
READ_ONLY_REFS:
  - revlog.rs:372-403 (`#[test] #[serial] fn test_env_variables()`: `std::env::set_var("GIT_DIR", git_dir);` … `std::env::remove_var("GIT_DIR");` … `assert_eq!(result.unwrap(), ());`)
  - revlog.rs:325-340 (tests module imports: serial, TempDir, repo_init, RepoPath, AsyncLog, AsyncLogResult)
  - sign.rs:704 test_x509_sign_and_verify_e2e: `std::env::set_var("GNUPGHOME", home);` at :755, `std::env::remove_var("GNUPGHOME");` at :870
  - sign.rs:879 test_openpgp_sign_and_verify_e2e: set at :907, remove at :991
  - Root cause (BUG-0014): `#[serial]` only orders tests that also carry `#[serial]`. While test_env_variables runs, GIT_DIR is set for every concurrently running test, so their `Repository::open_ext` calls can open the wrong repo (baseline: sync::commit::tests::test_commit saw (0, 0) instead of (1, 0) once).
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes. Don't change the SSH_AUTH_SOCK handling in test_ssh_sign_and_verify_e2e.

[PRE_GATE]
grep -qF '#[allow(clippy::too_many_lines)]' asyncgit/src/sync/remotes/push.rs

[MUTATION_SPEC]
1. revlog.rs test_env_variables: keep its body, but make it run in a child copy of the test binary with GIT_DIR set only there. New shape:
	#[test]
	fn test_env_variables() {
		const CHILD: &str = "ASYNCGIT_TEST_ENV_VARIABLES_CHILD";
		if std::env::var_os(CHILD).is_none() {
			let (_td, repo) = repo_init().unwrap();
			let status = std::process::Command::new(
				std::env::current_exe().unwrap(),
			)
			.args(["--exact", "revlog::tests::test_env_variables"])
			.env(CHILD, "1")
			.env("GIT_DIR", repo.path())
			.status()
			.unwrap();
			assert!(status.success(), "child test failed: {status}");
			return;
		}
		// child process: GIT_DIR was set by the parent for this process only
		<existing body from `let (tx_git, _rx_git) = unbounded();` through `assert_eq!(result.unwrap(), ());`, minus the set_var/remove_var lines and minus the parent's repo_init/git_dir lines>
	}
   Remove `#[serial]` from it. Remove the `std::env::set_var("GIT_DIR", git_dir);` and `std::env::remove_var("GIT_DIR");` lines. If `serial` is then unused in revlog.rs's tests module, remove `use serial_test::serial;`.
2. sign.rs tests module: add a restore guard
	struct EnvRestore(&'static str, Option<std::ffi::OsString>);
	impl EnvRestore {
		fn set(key: &'static str, value: &std::path::Path) -> Self {
			let old = std::env::var_os(key);
			std::env::set_var(key, value);
			Self(key, old)
		}
	}
	impl Drop for EnvRestore {
		fn drop(&mut self) {
			match self.1.take() {
				Some(v) => std::env::set_var(self.0, v),
				None => std::env::remove_var(self.0),
			}
		}
	}
3. sign.rs both gpg e2e tests: replace `std::env::set_var("GNUPGHOME", home);` with `let _gnupghome = EnvRestore::set("GNUPGHOME", home);` and delete the matching `std::env::remove_var("GNUPGHOME");`. Why: a failing assert used to leave GNUPGHOME pointing at a deleted temp dir for the rest of the run. Both tests stay `#[serial]`.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo clippy -p asyncgit --all-targets -- -D warnings && cargo test -p asyncgit --locked && ! grep -qF 'set_var("GIT_DIR"' asyncgit/src/revlog.rs && grep -qF 'ASYNCGIT_TEST_ENV_VARIABLES_CHILD' asyncgit/src/revlog.rs && grep -qF '.env("GIT_DIR", repo.path())' asyncgit/src/revlog.rs && ! grep -qF 'set_var("GNUPGHOME"' asyncgit/src/sync/sign.rs && test "$(grep -cF 'EnvRestore::set("GNUPGHOME", home)' asyncgit/src/sync/sign.rs)" = 2 && grep -qF 'impl Drop for EnvRestore' asyncgit/src/sync/sign.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 3M: gitui Clippy — reflow, key_config; Full Gate Green

* **Recommended Command:** `/goal`

Re-queue of STEP 3K (deferred in Phase 3: the agent image had no gpg/gpgsm/ssh-keygen, so asyncgit's signing e2e tests failed in the container; the image now installs them, see User Step: IMAGE). Block otherwise unchanged.

```text
[STEP_ID]
STEP 3M: Clear the last gitui clippy errors (ui/reflow.rs, keys/key_config.rs) so the full workspace gate (clippy --all-targets -D warnings + cargo test --workspace) passes.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/reflow.rs
  - src/keys/key_config.rs
READ_ONLY_REFS:
  - src/ui/reflow.rs:239 (`#[cfg(test)]`), the test-only `enum Composer` ending at :247 (`LineTruncator,`), `fn run_composer(which: Composer, ...)` at :249-251 (clippy::needless_pass_by_value), `let style = Default::default();` at :254, `width as u16` at :288, :293, :326, :329, :356, :361, :364 (clippy::cast_possible_truncation; `width` is usize)
  - src/keys/key_config.rs:148-149 (`#[test]` / `fn test_symbolic_links() {`, 102 lines; too_many_lines)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No production code changes.

[PRE_GATE]
grep -qF 'OptionsData::default()' src/options.rs && grep -qF 'impl Drop for EnvRestore' asyncgit/src/sync/sign.rs && grep -qF 'assert_eq!(response.stderr, "");' git2-hooks/src/lib.rs

[MUTATION_SPEC]
1. reflow.rs: add `#[derive(Clone, Copy)]` on the line above the test-only `enum Composer {`.
2. reflow.rs:254: `let style = Default::default();` → `let style = Style::default();` (add `use ratatui::style::Style;` to the tests module if it isn't imported).
3. reflow.rs: every `width as u16` in the tests module → `u16::try_from(width).unwrap()`.
4. key_config.rs: on the line between `#[test]` and `fn test_symbolic_links() {`, add
	#[allow(clippy::too_many_lines)] // one end-to-end symlinked-config scenario
   This is workaround-shaped: it silences too_many_lines for this single test only.

[POST_GATE]
cargo fmt --all -- --check && cargo build --workspace --all-targets --locked && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'width as u16' src/ui/reflow.rs && grep -qF 'u16::try_from(width).unwrap()' src/ui/reflow.rs && grep -qF '#[allow(clippy::too_many_lines)]' src/keys/key_config.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```
## Phase 4: Security hardening (git-parity threat model)

**Threat model (Phase 3 review decision):** match git. Repo-local `.git/config` is trusted the way git trusts it; libgit2 already refuses to open repos the user doesn't own (`safe.directory`), and asyncgit keeps that check on (`Repository::open_ext(.., FROM_ENV, ..)` in `asyncgit/src/sync/repository.rs:56-60`). Phase 4 fixes the places where gitui is looser than git or plainly buggy. The audit's "ignore repo-local config" fixes (P1-12, P1-13, and those parts of P1-02/P1-21) are parked, not done.

### STEP 4A: Credential URL Checks

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4A: Make asyncgit's credential lookup treat only http/https URLs as needing a password, use the push URL when extracting push credentials, and refuse remote URLs containing control characters before they reach the credential helper.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/cred.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/cred.rs:38-87 (need_username_password*: `let is_http = url.starts_with("http");` three times)
  - asyncgit/src/sync/cred.rs:89-176 (extract_username_password, _for_fetch, _for_push: each builds `url` then `CredentialHelper::new(&url)`; _for_push reads `.url()` only, unlike need_username_password_for_push at :72-87 which prefers `.pushurl()`)
  - asyncgit/src/error.rs:86 (`Generic(String)` variant)
  - git's CVE-2020-5260: a newline in the URL lets a remote inject extra key=value lines into the credential-helper protocol
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep every pub fn signature. Keep reading `credential.*` from `repo.config()` (git-parity: repo-local config is trusted).

[PRE_GATE]
true

[MUTATION_SPEC]
1. cred.rs: add two private helpers above `need_username_password`:
	/// true only for real http(s) URLs (`starts_with("http")` also matched `httpfoo://`)
	fn is_http_url(url: &str) -> bool {
		url::Url::parse(url)
			.is_ok_and(|u| matches!(u.scheme(), "http" | "https"))
	}

	/// a newline or other control character in the URL could inject
	/// lines into the credential-helper protocol (CVE-2020-5260 class)
	fn ensure_no_control_chars(url: &str) -> Result<()> {
		if url.chars().any(char::is_control) {
			return Err(Error::Generic(String::from(
				"remote url contains control characters",
			)));
		}
		Ok(())
	}
2. cred.rs: in all three need_username_password* functions, `let is_http = url.starts_with("http");` → `let is_http = is_http_url(&url);`.
3. cred.rs: in all three extract_username_password* functions, insert `ensure_no_control_chars(&url)?;` on the line before `let mut helper = CredentialHelper::new(&url);`.
4. cred.rs extract_username_password_for_push: build `url` the same way need_username_password_for_push does (prefer `remote.pushurl()`, fall back to `remote.url()`, else `Error::UnknownRemote`), so credentials are looked up for the URL the push actually goes to.
5. Tests, in cred.rs's tests module:
	#[test]
	fn test_is_http_url() {
		assert!(is_http_url("https://example.com/repo.git"));
		assert!(is_http_url("http://example.com/repo.git"));
		assert!(!is_http_url("httpfoo://example.com/repo.git"));
		assert!(!is_http_url("git@example.com:repo.git"));
		assert!(!is_http_url("ssh://git@example.com/repo.git"));
	}
	#[test]
	fn test_ensure_no_control_chars() {
		assert!(ensure_no_control_chars("https://example.com/repo.git").is_ok());
		assert!(ensure_no_control_chars("https://example.com/r\nhost=evil.example.com").is_err());
		assert!(ensure_no_control_chars("https://example.com/r\r").is_err());
	}
   cred.rs's tests module does not glob-import `super::*`; add `use super::{ensure_no_control_chars, is_http_url};` to its imports.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'starts_with("http")' asyncgit/src/sync/cred.rs && test "$(grep -cF 'ensure_no_control_chars(&url)?;' asyncgit/src/sync/cred.rs)" = 3 && test "$(grep -cF 'is_http_url(&url)' asyncgit/src/sync/cred.rs)" = 3 && grep -qE '\bfn test_ensure_no_control_chars\b' asyncgit/src/sync/cred.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4B: Don't Send One Remote's Credentials to Every Remote

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4B: In fetch_all, pass the user's credentials only to remotes on the same scheme/host/port as the default remote they were entered for; other remotes get none.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/remotes/mod.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/remotes/mod.rs:301-334 (`pub fn fetch_all(repo_path, basic_credential, progress_sender)`: loops over all remotes calling `fetch_from_remote(repo_path, &remote, basic_credential.clone(), None)?`)
  - asyncgit/src/sync/remotes/mod.rs:239 (`pub(crate) fn get_default_remote_in_repo(repo: &Repository) -> Result<String>`)
  - src/popups/fetch.rs:64-66 (the credentials come from `extract_username_password`, i.e. the default remote)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep fetch_all's signature.

[PRE_GATE]
true

[MUTATION_SPEC]
1. remotes/mod.rs: add a private helper above fetch_all:
	/// scheme, host and port of a remote's URL, used to keep credentials on the host they were entered for
	fn remote_url_origin(
		repo: &git2::Repository,
		name: &str,
	) -> Option<(String, String, Option<u16>)> {
		let remote = repo.find_remote(name).ok()?;
		let url = url::Url::parse(remote.url()?).ok()?;
		Some((
			url.scheme().to_owned(),
			url.host_str()?.to_owned(),
			url.port_or_known_default(),
		))
	}
2. remotes/mod.rs fetch_all: after `let remotes_count = remotes.len();`, add
	let cred_origin = get_default_remote_in_repo(&repo)
		.ok()
		.and_then(|name| remote_url_origin(&repo, &name));
   and in the loop pass
	let cred = if cred_origin.is_some()
		&& remote_url_origin(&repo, &remote) == cred_origin
	{
		basic_credential.clone()
	} else {
		None
	};
   to fetch_from_remote instead of `basic_credential.clone()`.
3. Test, in remotes/mod.rs's tests module:
	#[test]
	fn test_remote_url_origin() {
		let (_td, repo) = repo_init().unwrap();
		repo.remote("origin", "https://example.com/a.git").unwrap();
		repo.remote("same", "https://example.com:443/c.git").unwrap();
		repo.remote("other", "https://example.org/b.git").unwrap();
		repo.remote("ssh", "git@example.com:a.git").unwrap();
		let origin = remote_url_origin(&repo, "origin");
		assert!(origin.is_some());
		assert_eq!(remote_url_origin(&repo, "same"), origin);
		assert_ne!(remote_url_origin(&repo, "other"), origin);
		assert_eq!(remote_url_origin(&repo, "ssh"), None);
	}
   Use the tests module's existing `repo_init` import; add `use super::remote_url_origin;` if the module doesn't glob-import `super::*`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE '\bfn remote_url_origin\(' asyncgit/src/sync/remotes/mod.rs && grep -qF 'remote_url_origin(&repo, &remote) == cred_origin' asyncgit/src/sync/remotes/mod.rs && grep -qE '\bfn test_remote_url_origin\b' asyncgit/src/sync/remotes/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4C: Redact Passwords from Debug Output and Logs

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4C: Stop BasicAuthCredential's Debug output and the credentials callback's debug log from printing passwords or URL userinfo (gitui -l writes a trace log).

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/cred.rs
  - asyncgit/src/sync/remotes/callbacks.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/cred.rs:15-22 (`#[derive(Debug, Clone, Default, PartialEq, Eq)] pub struct BasicAuthCredential { pub username: Option<String>, pub password: Option<String> }`)
  - asyncgit/src/sync/remotes/callbacks.rs:179-187 (`fn credentials(&self, url: &str, ...)` then `log::debug!("creds: '{url}' {username_from_url:?} ({allowed_types:?})",);`)
  - PushRequest/FetchRequest/PushTagsRequest derive Debug and contain BasicAuthCredential, so the manual Debug covers them.
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep BasicAuthCredential's fields, Clone/Default/PartialEq/Eq derives and pub API.

[PRE_GATE]
grep -qF 'ensure_no_control_chars(&url)?;' asyncgit/src/sync/cred.rs

[MUTATION_SPEC]
1. cred.rs: remove `Debug` from BasicAuthCredential's derive list and add
	impl std::fmt::Debug for BasicAuthCredential {
		fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
			f.debug_struct("BasicAuthCredential")
				.field("username", &self.username)
				.field(
					"password",
					&self.password.as_ref().map(|_| "<redacted>"),
				)
				.finish()
		}
	}
2. callbacks.rs credentials: replace the `log::debug!("creds: ...")` call with
		let shown_url = url::Url::parse(url).map_or_else(
			|_| String::from("<unparsable url>"),
			|mut u| {
				let _ = u.set_password(None);
				u.to_string()
			},
		);
		log::debug!(
			"creds: '{shown_url}' {username_from_url:?} ({allowed_types:?})",
		);
3. Test, in cred.rs's tests module:
	#[test]
	fn test_debug_redacts_password() {
		let cred = BasicAuthCredential::new(
			Some(String::from("testuser")),
			Some(String::from("s3cret-value")),
		);
		let shown = format!("{cred:?}");
		assert!(shown.contains("testuser"));
		assert!(!shown.contains("s3cret-value"));
		assert!(shown.contains("<redacted>"));
	}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'impl std::fmt::Debug for BasicAuthCredential' asyncgit/src/sync/cred.rs && ! grep -qF "\"creds: '{url}'" asyncgit/src/sync/remotes/callbacks.rs && grep -qF 'u.set_password(None)' asyncgit/src/sync/remotes/callbacks.rs && grep -qE '\bfn test_debug_redacts_password\b' asyncgit/src/sync/cred.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4D: Hook Path Expansion and Executable Check

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4D: Expand only `~` in core.hooksPath (as git does, not $VARS), treat only regular files as executable hooks, and pass `--` before the hook path in the sh fallback.

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/src/hookspath.rs
READ_ONLY_REFS:
  - git2-hooks/src/hookspath.rs:62-70 (`fn expand_path`: `let hook_expanded = shellexpand::full(path.as_os_str().to_str().ok_or(HooksError::PathToString)?,)?;`)
  - git2-hooks/src/hookspath.rs:250-256 (`match run_command(&mut Command::new(&hook)) { Err(err) if err.raw_os_error() == Some(ENOEXEC) => { run_command(sh_command().arg(&hook)) } ...`)
  - git2-hooks/src/hookspath.rs:294-308 (`fn is_executable`: `permissions.mode() & 0o111 != 0`; a directory with mode 0755 counts as executable)
  - git2-hooks/src/hookspath.rs:315- (test module: test_hookspath_relative, test_hookspath_absolute)
  - `shellexpand::tilde(&str) -> Cow<str>` (infallible)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the Windows `sh -c` branch and the `HooksError::ShellExpand` variant (error.rs) unchanged.

[PRE_GATE]
true

[MUTATION_SPEC]
1. hookspath.rs expand_path: `shellexpand::full(...)?` → `shellexpand::tilde(...)` (drop the trailing `?`; the `.ok_or(HooksError::PathToString)?` on the str conversion stays). Why: git expands only `~` in core.hooksPath; `$VAR` expansion let config pull environment values into the hook path.
2. hookspath.rs unix ENOEXEC fallback: `run_command(sh_command().arg(&hook))` → `run_command(sh_command().arg("--").arg(&hook))`.
3. hookspath.rs unix is_executable: return `metadata.is_file() && permissions.mode() & 0o111 != 0` (a directory named like a hook is not a hook).
4. Tests, in hookspath.rs's test module:
	#[test]
	fn test_hookspath_does_not_expand_env_vars() {
		assert_eq!(
			HookPaths::expand_path(
				Path::new("$HOME/hooks/pre-commit"),
				Path::new("example_git_root"),
			)
			.unwrap(),
			Path::new("example_git_root").join("$HOME/hooks/pre-commit")
		);
	}
	#[cfg(unix)]
	#[test]
	fn test_directory_is_not_executable() {
		let dir = tempfile::tempdir().unwrap();
		assert!(!super::is_executable(dir.path()));
	}
   If `tempfile` is not a git2-hooks dev-dependency, write the directory test with `std::env::temp_dir()` instead (an existing directory).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'shellexpand::full' git2-hooks/src/hookspath.rs && grep -qF 'shellexpand::tilde(' git2-hooks/src/hookspath.rs && grep -qF 'sh_command().arg("--").arg(&hook)' git2-hooks/src/hookspath.rs && grep -qF 'metadata.is_file()' git2-hooks/src/hookspath.rs && grep -qE '\bfn test_hookspath_does_not_expand_env_vars\b' git2-hooks/src/hookspath.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4E: SSH `key::` Literals of Any Key Type

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4E: Treat every `key::<literal>` user.signingKey as an inline key written to a temp file (as git does), not only literals starting with `ssh-`; today `key::ecdsa-sha2-…` or `key::sk-ssh-…` is passed to `ssh-keygen -f` as if it were a file path.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/sign.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/sign.rs:193-234 (ssh branch of SignBuilder::from_gitconfig: strips `key::`, then `if signing_key.starts_with("ssh-") { write_signing_key_to_temp_file .. } else { (signing_key, None) }`)
  - asyncgit/src/sync/sign.rs:521-539 (test_ssh_keyliteral_config: `config.set_str("user.signingKey", "ssh-ed25519 test")`, asserts `PathBuf::from(sign.signing_key()).is_file()`)
  - git-config(1) user.signingKey: "If gpg.format is set to ssh this can contain the path to either your private ssh key or the public key ... Alternatively it can contain a public key prefixed with key:: directly"; git also still accepts a bare `ssh-` literal.
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change the GPG/x509 branches or the e2e tests.

[PRE_GATE]
true

[MUTATION_SPEC]
1. sign.rs ssh branch: replace the strip + `starts_with("ssh-")` logic with
				// `key::<literal>` is git's syntax for an inline key; a bare
				// `ssh-…` value is also treated as a literal (legacy git behavior)
				let (literal, signing_key) =
					match signing_key.strip_prefix("key::") {
						Some(rest) => (true, rest.to_string()),
						None => (
							signing_key.starts_with("ssh-"),
							signing_key,
						),
					};
   and use `if literal {` where the code had `if signing_key.starts_with("ssh-") {`.
2. Test, next to test_ssh_keyliteral_config:
	#[test]
	fn test_ssh_key_prefixed_literal_any_type() -> Result<()> {
		use std::path::PathBuf;
		let (_tmp_dir, repo) = repo_init_empty()?;
		{
			let mut config = repo.config()?;
			config.set_str("gpg.format", "ssh")?;
			config.set_str("user.signingKey", "key::ecdsa-sha2-nistp256 test")?;
		}
		let sign = SignBuilder::from_gitconfig(&repo, &repo.config()?)?;
		let path = PathBuf::from(sign.signing_key());
		assert!(path.is_file());
		assert_eq!(std::fs::read_to_string(path)?.trim_end(), "ecdsa-sha2-nistp256 test");
		Ok(())
	}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'match signing_key.strip_prefix("key::")' asyncgit/src/sync/sign.rs && ! grep -qF 'if signing_key.starts_with("ssh-") {' asyncgit/src/sync/sign.rs && grep -qE '\bfn test_ssh_key_prefixed_literal_any_type\b' asyncgit/src/sync/sign.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4F: Don't Write Through Symlinks When Discarding Lines

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4F: Make repo_write_file refuse to write through a symlink, so discarding lines of a symlinked file can't overwrite the file it points to (possibly outside the repo).

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/utils.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/utils.rs:181-193 (`pub(crate) fn repo_write_file(repo, file, content)`: `File::create(work_dir(repo)?.join(file))` then `write_all`)
  - asyncgit/src/sync/staging/discard_tracked.rs:40 (the one production caller: `repo_write_file(&repo, file_path, new_content.as_str())?;`)
  - asyncgit/src/error.rs:86 (`Generic(String)`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the signature; all existing test callers write regular files and must keep working.

[PRE_GATE]
true

[MUTATION_SPEC]
1. utils.rs repo_write_file: before `File::create`, add
	if std::fs::symlink_metadata(file_path)
		.is_ok_and(|m| m.file_type().is_symlink())
	{
		return Err(Error::Generic(format!(
			"refusing to write through symlink: {file_path}"
		)));
	}
2. Test, in utils.rs's tests module:
	#[cfg(unix)]
	#[test]
	fn test_repo_write_file_refuses_symlink() {
		let (_td, repo) = repo_init().unwrap();
		let root = repo.workdir().unwrap();
		let outside = tempfile::NamedTempFile::new().unwrap();
		std::fs::write(outside.path(), "keep").unwrap();
		std::os::unix::fs::symlink(outside.path(), root.join("link.txt")).unwrap();
		assert!(repo_write_file(&repo, "link.txt", "overwritten").is_err());
		assert_eq!(std::fs::read_to_string(outside.path()).unwrap(), "keep");
	}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'refusing to write through symlink' asyncgit/src/sync/utils.rs && grep -qE '\bfn test_repo_write_file_refuses_symlink\b' asyncgit/src/sync/utils.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4G: Run the Editor the Way git Does

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 4G: Launch the external editor through `sh -c '<editor> "$@"'` like git (so quoted editor commands work), treat a non-zero editor exit as an error (`:cq` aborts), and stop the terminal-restore guard from panicking.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/externaleditor.rs
READ_ONLY_REFS:
  - src/popups/externaleditor.rs:47-115 (`pub fn open_file_in_editor(repo, path)`: `defer! { io::stdout().execute(EnterAlternateScreen).expect("reset terminal"); }`, editor lookup GIT_EDITOR → core.editor → VISUAL → EDITOR → "vi", hand-rolled split on the first `"`/space, then `Command::new(command).current_dir(work_dir).args(args).status()` ignoring the exit status)
  - git's run-command.c prepare_shell_cmd / editor.c launch_specified_editor: the editor string is run as `sh -c '<editor> "$@"' '<editor>' <file>`; a non-zero exit makes git report "There was a problem with the editor" and abort.
  - Callers: src/popups/commit.rs (commit message editing) treats Err as "don't use the edited message".
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the editor lookup order (GIT_EDITOR, core.editor, VISUAL, EDITOR, vi) and the empty-editor error.

[PRE_GATE]
true

[MUTATION_SPEC]
1. defer! block: `io::stdout().execute(EnterAlternateScreen).expect("reset terminal");` → `if let Err(e) = io::stdout().execute(EnterAlternateScreen) { log::error!("reset terminal failed: {e}"); }`.
2. Replace the hand-rolled splitting (from the `// TODO: proper handling arguments containing whitespaces` comment through the `Command::new(command.clone())...` call) with, under `#[cfg(unix)]`:
		if editor.trim().is_empty() {
			bail!("editor env variable found empty: {}", environment_options.join(" or "));
		}
		let status = Command::new("sh")
			.current_dir(&work_dir)
			.arg("-c")
			.arg(format!("{editor} \"$@\""))
			.arg(&editor)
			.arg(&path)
			.status()
			.map_err(|e| anyhow!("\"{editor}\": {e}"))?;
		if !status.success() {
			bail!("editor \"{editor}\" exited with {status}");
		}
   and keep the existing splitting code under `#[cfg(not(unix))]` (still followed by the same `status.success()` check). Remove imports that become unused on unix.
3. Tests, in externaleditor.rs (add `#[cfg(test)] mod tests` if absent; unix only). Factor the launch into `fn run_editor(editor: &str, work_dir: &Path, path: &Path) -> Result<()>` holding item 2's unix code, call it from open_file_in_editor, and test it:
	#[cfg(unix)]
	#[test]
	fn test_run_editor_quoted_command() {
		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		std::fs::write(&file, "").unwrap();
		run_editor("sh -c 'printf edited > \"$1\"' sh", dir.path(), &file).unwrap();
		assert_eq!(std::fs::read_to_string(&file).unwrap(), "edited");
	}
	#[cfg(unix)]
	#[test]
	fn test_run_editor_nonzero_exit_is_error() {
		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		std::fs::write(&file, "").unwrap();
		assert!(run_editor("false", dir.path(), &file).is_err());
	}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'expect("reset terminal")' src/popups/externaleditor.rs && grep -qF 'format!("{editor} \"$@\"")' src/popups/externaleditor.rs && grep -qF '!status.success()' src/popups/externaleditor.rs && grep -qE '\bfn run_editor\(' src/popups/externaleditor.rs && grep -qE '\bfn test_run_editor_nonzero_exit_is_error\b' src/popups/externaleditor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4H: Clipboard Tool Lookup and OSC 52 Flush

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4H: Fail fast when a clipboard tool isn't on PATH (instead of spawning a bare name), ignore an empty WAYLAND_DISPLAY, and flush the OSC 52 escape so it reaches the terminal.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/clipboard.rs
READ_ONLY_REFS:
  - src/clipboard.rs:13-15 (`let binary = which(command).ok().unwrap_or_else(|| PathBuf::from(command));`)
  - src/clipboard.rs:71-83 (`fn copy_string_osc52(text, out)`: `write!(out, "\x1b]52;...\x07", ...)?; Ok(())` with no flush)
  - src/clipboard.rs:118-121 (`if std::env::var("WAYLAND_DISPLAY").is_ok() { return copy_string_wayland(text); }`)
  - src/clipboard.rs tests: clipboard::tests::test_copy_string_osc52
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the fallback order (wl-copy → OSC 52; xclip → xsel → OSC 52; WSL clip.exe).

[PRE_GATE]
true

[MUTATION_SPEC]
1. exec_copy_with_args: `let binary = which(command).ok().unwrap_or_else(|| PathBuf::from(command));` → `let binary = which(command).map_err(|e| anyhow!("`{command}` not found: {e}"))?;`. Remove `use std::path::PathBuf;` if it becomes unused.
2. copy_string_osc52: after the `write!(...)?;` add `out.flush()?;`.
3. copy_string (unix, non-macos): `std::env::var("WAYLAND_DISPLAY").is_ok()` → `std::env::var("WAYLAND_DISPLAY").is_ok_and(|v| !v.is_empty())`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'unwrap_or_else(|| PathBuf::from(command))' src/clipboard.rs && grep -qF 'out.flush()?;' src/clipboard.rs && grep -qF 'is_ok_and(|v| !v.is_empty())' src/clipboard.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4I: Private Trace Log File

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4I: Create the `-l` trace log with mode 0600 and refuse to write it through a symlink; the trace log records remote URLs and command lines.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/args.rs
READ_ONLY_REFS:
  - src/args.rs:194-212 (`fn setup_logging(path_override: Option<PathBuf>)`: `WriteLogger::init(LevelFilter::Trace, Config::default(), File::create(path)?)?;`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the default log location (`<cache dir>/gitui/gitui.log`) and the `--logfile` override.

[PRE_GATE]
true

[MUTATION_SPEC]
1. args.rs: add
	fn open_log_file(path: &Path) -> Result<File> {
		if fs::symlink_metadata(path)
			.is_ok_and(|m| m.file_type().is_symlink())
		{
			bail!("refusing to write log through symlink: {}", path.display());
		}
		let mut options = fs::OpenOptions::new();
		options.write(true).create(true).truncate(true);
		#[cfg(unix)]
		{
			use std::os::unix::fs::OpenOptionsExt;
			options.mode(0o600);
		}
		Ok(options.open(path)?)
	}
   and in setup_logging use `open_log_file(&path)?` instead of `File::create(path)?`. Add `bail` to the `anyhow` import and `Path` to the std imports if missing.
2. Tests, in args.rs (add `#[cfg(test)] mod tests` if absent):
	#[cfg(unix)]
	#[test]
	fn test_open_log_file_mode_0600() {
		use std::os::unix::fs::PermissionsExt;
		let dir = tempfile::tempdir().unwrap();
		let path = dir.path().join("gitui.log");
		drop(open_log_file(&path).unwrap());
		assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
	}
	#[cfg(unix)]
	#[test]
	fn test_open_log_file_refuses_symlink() {
		let dir = tempfile::tempdir().unwrap();
		let target = dir.path().join("target.txt");
		fs::write(&target, "keep").unwrap();
		let link = dir.path().join("gitui.log");
		std::os::unix::fs::symlink(&target, &link).unwrap();
		assert!(open_log_file(&link).is_err());
		assert_eq!(fs::read_to_string(&target).unwrap(), "keep");
	}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE '\bfn open_log_file\(' src/args.rs && grep -qF 'options.mode(0o600)' src/args.rs && ! grep -qF 'File::create(path)?' src/args.rs && grep -qE '\bfn test_open_log_file_refuses_symlink\b' src/args.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4J: Credential Prompt Clears and Hides Both Inputs

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4J: When the credential prompt is closed, hide and clear both the username and password inputs, so the next prompt doesn't draw a stale password box over the username box (which made the next password get typed visibly into the username field).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/cred.rs
READ_ONLY_REFS:
  - src/components/cred.rs:147-150 (`fn hide(&mut self) { self.cred = BasicAuthCredential::new(None, None); self.visible = false; }`)
  - src/components/cred.rs:61-68 (draw: draws input_username then input_password when visible)
  - src/components/cred.rs:152-160 (show: shows input_username if no username yet, else input_password)
  - TextInputComponent has `hide()` and `clear()` (used at cred.rs:135-136)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change how push/pull/fetch react to the prompt closing (that is P2-10, a later phase).

[PRE_GATE]
true

[MUTATION_SPEC]
1. cred.rs hide(): add, after resetting `self.cred`:
		self.input_username.hide();
		self.input_username.clear();
		self.input_password.hide();
		self.input_password.clear();

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'self.input_username.clear();' src/components/cred.rs && test "$(grep -cF 'self.input_password.clear();' src/components/cred.rs)" -ge 2 && test "$(grep -cF 'self.input_username.hide();' src/components/cred.rs)" -ge 2

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 4K: commit.template Expands Only `~`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 4K: Expand only `~` in commit.template (as git does), not $VARS, so config can't make gitui read a file named by an environment variable into the commit box.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/commit.rs
READ_ONLY_REFS:
  - src/popups/commit.rs:409-415 (`.and_then(|path| { shellexpand::full(path.as_str()).ok().and_then(|path| { PathBuf::from_str(path.as_ref()).ok() }) })`)
  - `shellexpand::tilde(&str) -> Cow<str>` (infallible)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep reading commit.template from repo config (git-parity). Don't change COMMIT_EDITMSG handling.

[PRE_GATE]
true

[MUTATION_SPEC]
1. commit.rs: replace that `.and_then` closure with
					.and_then(|path| {
						PathBuf::from_str(
							shellexpand::tilde(path.as_str()).as_ref(),
						)
						.ok()
					})

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'shellexpand::full' src/popups/commit.rs && grep -qF 'shellexpand::tilde(path.as_str())' src/popups/commit.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

## Phase 5: Crashes and data loss

**Snippets in this phase show intent and shape.** Crates deny `clippy::all, pedantic, nursery`. If clippy rejects a snippet's exact shape (for example `option_if_let_else`), use the form clippy suggests and keep the behavior. The POST_GATE markers are short fixed strings chosen to survive that and rustfmt's `max_width = 70`.

**Order matters:** 5A adds the error boundaries in `App`; later steps (5G and others) rely on them to turn a returned `Err` into an error popup instead of exiting the TUI.

### STEP 5A: Error Boundaries in App

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 5A: Stop a failing internal event or component key handler from exiting gitui: catch the error per event, show it in the error popup, and keep the editor-launch path from leaving input polling switched off.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
READ_ONLY_REFS:
  - src/app.rs:722-737 (`fn process_internal_events`: `flags.insert(self.process_internal_event(e)?);` inside `loop { let front = self.queue.pop(); ... }`)
  - src/app.rs:306-317 (`pub fn event`: `if event_pump(&ev, self.components_mut().as_mut_slice())?.is_consumed() {`)
  - src/app.rs:370-397 (InputState::Paused branch: `let changes = self.status_tab.get_files_changes()?; self.commit_popup.show_editor(changes)` then `if let Err(e) = result { ... }` then `self.input.set_polling(true);`)
  - src/gitui.rs:123 (`self.app.event(ev)?;` — any Err returned from App::event ends the program)
  - Audit P1-23: RewordCommit on a dirty repo, Push/PushTags with no remote, ResetHunk/ResetLines failures, stage_remove_all, get_stashes, amend and get_files_changes all reach `?` here today and quit the TUI.
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change process_internal_event's or process_confirmed_action's bodies in this step.

[PRE_GATE]
true

[MUTATION_SPEC]
1. process_internal_events: replace `flags.insert(self.process_internal_event(e)?);` with an error boundary:
				let is_error_msg =
					matches!(e, InternalEvent::ShowErrorMsg(_));
				let result = self.process_internal_event(e);
				if let Err(err) = &result {
					log::error!("internal event failed: {err:?}");
					if !is_error_msg {
						self.queue.push(InternalEvent::ShowErrorMsg(
							format!("{err}"),
						));
					}
				}
				flags.insert(result.unwrap_or_else(|_| NeedsUpdate::ALL));
   Why: one failing event used to abort the loop and the program. `is_error_msg` stops a failing error popup from re-queueing itself forever.
2. App::event: replace `event_pump(&ev, self.components_mut().as_mut_slice())?` with a call whose error is caught the same way: on Err, `log::error!`, push `InternalEvent::ShowErrorMsg(format!("{err}"))`, and treat the event as consumed (`flags.insert(NeedsUpdate::ALL)`); the later `self.process_queue(flags)?` then shows the popup.
3. InputState::Paused branch: move `get_files_changes()` into the result so its error goes to the existing `if let Err(e) = result` popup and `self.input.set_polling(true);` always runs:
					} else {
						self.status_tab
							.get_files_changes()
							.and_then(|changes| {
								self.commit_popup.show_editor(changes)
							})
					};
   (If the borrow checker rejects the closure, bind `let changes = self.status_tab.get_files_changes();` first and `match`/`and_then` on it.)
4. Tests: none new (App needs a terminal); the full workspace gate is the check.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'flags.insert(self.process_internal_event(e)?)' src/app.rs && grep -qF 'matches!(e, InternalEvent::ShowErrorMsg(_))' src/app.rs && grep -qF 'internal event failed' src/app.rs && ! grep -qF 'self.status_tab.get_files_changes()?;' src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5B: Delete the Right Remote Branch

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 5B: Deleting a remote branch whose name contains `/` (refs/remotes/upstream/feat/login) deletes `feat/login` on `upstream`, instead of `login` on whatever remote the push would pick.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/popups/push.rs
READ_ONLY_REFS:
  - src/app.rs:1060-1086 (`fn delete_remote_branch(&mut self, branch_ref: &str) -> Result<()>`: `branch_ref.rsplit('/').next()` → `InternalEvent::Push(name.to_string(), PushType::Branch, false, true)`, then `self.select_branch_popup.update_branches()?`)
  - src/popups/branchlist.rs:679-690 (the action carries `BranchInfo::reference`, the full ref name, e.g. `refs/remotes/origin/feat/x`)
  - src/popups/push.rs:91-125 (`pub fn push(&mut self, branch, push_type, force, delete) -> Result<()>`), push.rs `fn push_to_remote(...)`: remote = `get_branch_remote(..)` upstream, else `get_default_remote_for_push(..)`
  - asyncgit::sync::get_remotes(repo_path) -> Result<Vec<String>> (asyncgit/src/sync/remotes/mod.rs:86)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep `PushPopup::push`'s signature and the InternalEvent::Push variant unchanged.

[PRE_GATE]
grep -qF 'internal event failed' src/app.rs

[MUTATION_SPEC]
1. app.rs: add a free function
	/// split `refs/remotes/<remote>/<branch>` into (remote, branch),
	/// matching the longest configured remote name (remote and branch
	/// names may both contain `/`)
	fn split_remote_branch_ref<'a>(
		branch_ref: &'a str,
		remotes: &[String],
	) -> Option<(String, &'a str)> {
		let rest = branch_ref.strip_prefix("refs/remotes/")?;
		remotes
			.iter()
			.filter(|r| {
				rest.len() > r.len() + 1
					&& rest.starts_with(r.as_str())
					&& rest.as_bytes()[r.len()] == b'/'
			})
			.max_by_key(|r| r.len())
			.map(|r| (r.clone(), &rest[r.len() + 1..]))
	}
2. app.rs delete_remote_branch: get remotes with `sync::get_remotes(&self.repo.borrow())`; on Err push ShowErrorMsg and return Ok(()). With `Some((remote, branch)) = split_remote_branch_ref(branch_ref, &remotes)` call `self.push_popup.delete_remote_branch(remote, branch.to_string())?`; on None push `InternalEvent::ShowErrorMsg(format!("Failed to find the remote and branch in {branch_ref}"))`. Keep `self.select_branch_popup.update_branches()?` at the end.
3. push.rs: add a field `remote_override: Option<String>` (init `None`). Move the current body of `pub fn push(..)` into a private `fn start_push(&mut self, branch: String, push_type: PushType, force: bool, delete: bool) -> Result<()>`. New:
	pub fn push(&mut self, branch: String, push_type: PushType, force: bool, delete: bool) -> Result<()> {
		self.remote_override = None;
		self.start_push(branch, push_type, force, delete)
	}
	/// delete `branch` on the given `remote` (not the upstream/default remote)
	pub fn delete_remote_branch(&mut self, remote: String, branch: String) -> Result<()> {
		self.remote_override = Some(remote);
		self.start_push(branch, PushType::Branch, false, true)
	}
   In push_to_remote, use `self.remote_override.clone()` when it is Some, before the upstream/default lookup.
4. Tests, in a new `#[cfg(test)] mod tests { use super::split_remote_branch_ref; ... }` at the end of app.rs:
	#[test]
	fn test_split_remote_branch_ref() {
		let remotes = vec![String::from("origin"), String::from("upstream"), String::from("team/fork")];
		assert_eq!(split_remote_branch_ref("refs/remotes/upstream/feat/login", &remotes), Some((String::from("upstream"), "feat/login")));
		assert_eq!(split_remote_branch_ref("refs/remotes/origin/main", &remotes), Some((String::from("origin"), "main")));
		assert_eq!(split_remote_branch_ref("refs/remotes/team/fork/x/y", &remotes), Some((String::from("team/fork"), "x/y")));
		assert_eq!(split_remote_branch_ref("refs/remotes/unknown/main", &remotes), None);
		assert_eq!(split_remote_branch_ref("refs/heads/main", &remotes), None);
		assert_eq!(split_remote_branch_ref("refs/remotes/origin/", &remotes), None);
	}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF "branch_ref.rsplit('/')" src/app.rs && grep -qE '\bfn split_remote_branch_ref\b' src/app.rs && grep -qE '\bfn test_split_remote_branch_ref\b' src/app.rs && grep -qE '\bpub fn delete_remote_branch\(' src/popups/push.rs && grep -qF 'remote_override' src/popups/push.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5C: Tag Delete Without a Remote, Stage-Remove-All Errors

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5C: After a local tag delete, always refresh the tag list and only ask about deleting the remote tag when a default remote exists; show a stage-remove-all failure as an error popup and don't announce a file move that didn't happen.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/components/changes.rs
READ_ONLY_REFS:
  - src/app.rs:1041-1058 (`fn delete_tag`: `let remote = sync::get_default_remote(&self.repo.borrow())?;` then ConfirmAction(DeleteRemoteTag) then `self.tags_popup.update_tags()?;` — with no remote the `?` skips the tag-list refresh)
  - src/components/changes.rs:266-279 (`} else { self.stage_remove_all()?; } self.queue.push(InternalEvent::StatusLastFileMoved);`; the working-dir branch already uses `try_or_popup!(self, "staging all error:", self.index_add_all())`)
  - `try_or_popup!` macro: src/components/utils/mod.rs:13-26
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qE '\bfn split_remote_branch_ref\b' src/app.rs

[MUTATION_SPEC]
1. app.rs delete_tag, success branch: call `self.tags_popup.update_tags()?;` first, then `if let Ok(remote) = sync::get_default_remote(&self.repo.borrow()) { self.queue.push(InternalEvent::ConfirmAction(Action::DeleteRemoteTag(tag_name, remote))); }`.
2. changes.rs: replace `self.stage_remove_all()?;` with `try_or_popup!(self, "unstaging all error:", self.stage_remove_all());`.
3. changes.rs: push `InternalEvent::StatusLastFileMoved` only when the stage/unstage call succeeded. Restructure so each branch computes `let ok = <call>.is_ok()` (logging/popup on Err as try_or_popup! does) and push StatusLastFileMoved `if ok`. If that's cleaner with a small helper, add one in changes.rs.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'sync::get_default_remote(&self.repo.borrow())?' src/app.rs && grep -qF 'if let Ok(remote) = sync::get_default_remote(' src/app.rs && ! grep -qF 'self.stage_remove_all()?;' src/components/changes.rs && grep -qF '"unstaging all error:"' src/components/changes.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5D: Tree Underflow Panics

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5D: Remove the u8 underflow in filetreelist's show_element when the selected item sits at indent 0, and the usize underflow in StatusTree::selection_updown's search loop.

[SCOPE_LOCK]
ALLOWED_FILES:
  - filetreelist/src/filetreeitems.rs
  - src/components/utils/statustree.rs
READ_ONLY_REFS:
  - filetreelist/src/filetreeitems.rs:214-222 and :254-262 (`} else if item.info().indent() == current_folder.1 - 1 {` and `if item.info().indent() == current_folder.1 - 1 {`; `current_folder.1` is a u8 indent, 0 for top-level items → debug-build panic, wrap in release)
  - src/components/utils/statustree.rs:209-238 (selection_updown: `let mut cur_index_find = current_index;` … loop … `if current_index == 0 { current_index_in_available_selections = 0; break; }` then `cur_index_find -= 1;` — the guard tests the wrong variable, so cur_index_find underflows when the selection isn't in available_selections)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change which items are shown/selected for valid input.

[PRE_GATE]
grep -qF 'internal event failed' src/app.rs

[MUTATION_SPEC]
1. filetreeitems.rs, both sites: `item.info().indent() == current_folder.1 - 1` → `current_folder.1.checked_sub(1) == Some(item.info().indent())`.
2. statustree.rs selection_updown: `if current_index == 0 {` → `if cur_index_find == 0 {` (the comment "This should never happen" stays).
3. Tests:
   - filetreeitems.rs tests module: `test_show_element_top_level_no_underflow` — build items from paths `["a.txt", "b/c.txt"]` with the module's existing constructor helpers, call the show-element path on the index of "a.txt" (indent 0), and assert it returns without panicking and "a.txt" is visible.
   - statustree.rs tests module: `test_selection_updown_missing_index_no_underflow` — build a StatusTree from items `["a", "b/c"]` with the module's existing helpers, call `selection_updown` with a `current_index` that is not in `available_selections` (collapse "b" first so index of "b/c" is hidden), for both `up` and down, and assert no panic.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'current_folder.1 - 1' filetreelist/src/filetreeitems.rs && test "$(grep -cF 'current_folder.1.checked_sub(1)' filetreelist/src/filetreeitems.rs)" = 2 && grep -qF 'if cur_index_find == 0 {' src/components/utils/statustree.rs && grep -qE '\bfn test_show_element_top_level_no_underflow\b' filetreelist/src/filetreeitems.rs && grep -qE '\bfn test_selection_updown_missing_index_no_underflow\b' src/components/utils/statustree.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5E: Commit List and Status Tree Panics

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5E: Stop the commit list panicking when its selection is past the loaded commits, and the file trees panicking on paths that aren't valid UTF-8.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/commitlist.rs
  - src/components/status_tree.rs
  - src/components/utils/filetree.rs
READ_ONLY_REFS:
  - src/components/commitlist.rs:47 (`commits: IndexSet<CommitId>`), :277 (`entry == &self.commits[self.selection]`), :711 (`let commit = self.commits[self.selection];`) — IndexSet indexing panics when out of range (empty or shrunk list)
  - src/components/status_tree.rs:174-178 (`Path::new(&status_item.path).file_name().and_then(std::ffi::OsStr::to_str).expect("invalid path.");`)
  - src/components/utils/filetree.rs:213 (`String::from(c.to_str().expect("invalid path"))`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qF 'internal event failed' src/app.rs

[MUTATION_SPEC]
1. commitlist.rs:277: `entry == &self.commits[self.selection]` → `self.commits.get_index(self.selection) == Some(entry)`.
2. commitlist.rs:711 selection_highlighted: get the commit with `self.commits.get_index(self.selection)` and return `false` when it is None.
3. status_tree.rs:178: replace `.expect("invalid path.")` with `.unwrap_or(status_item.path.as_str())` (show the full path rather than panic).
4. utils/filetree.rs:213: `String::from(c.to_str().expect("invalid path"))` → `c.to_string_lossy().into_owned()`.
5. Test, in commitlist.rs's tests module: `test_selection_highlighted_empty_list` — build an empty CommitList the way the module's existing tests build one, set highlights to `Some` of any IndexSet, and assert `!list.selection_highlighted()`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'self.commits[self.selection]' src/components/commitlist.rs && ! grep -qF 'expect("invalid path' src/components/status_tree.rs && ! grep -qF 'expect("invalid path' src/components/utils/filetree.rs && grep -qE '\bfn test_selection_highlighted_empty_list\b' src/components/commitlist.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5F: Tag, Blame and Remote List Panics

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5F: Remove the empty-list underflows in the tag list and blame popup, the out-of-bounds blame line lookup, and the off-by-one in the remote list's selection check.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/taglist.rs
  - src/popups/blame_file.rs
  - src/popups/remotelist.rs
READ_ONLY_REFS:
  - src/popups/taglist.rs:391 (`self.tags.as_ref().map_or(0, |tags| tags.len() - 1);`)
  - src/popups/blame_file.rs:329 (`let max_line = blame_result.lines().len() - 1;`), :706 (`.map_or(0, |file_blame| file_blame.lines().len() - 1)`), :788 (`file_blame.lines()[selected]`); :623 `lines()[line_number - 1]` is already guarded by `if line_number == 0` and stays
  - src/popups/remotelist.rs:416-419 (`fn valid_selection`: `self.remote_names.len() >= self.selection as usize`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qF 'internal event failed' src/app.rs

[MUTATION_SPEC]
1. taglist.rs:391: `tags.len() - 1` → `tags.len().saturating_sub(1)`.
2. blame_file.rs:329 and :706: `lines().len() - 1` → `lines().len().saturating_sub(1)`.
3. blame_file.rs:788: `file_blame.lines()[selected].0.as_ref().map(|hunk| hunk.commit_id)` → `file_blame.lines().get(selected).and_then(|line| line.0.as_ref()).map(|hunk| hunk.commit_id)`.
4. remotelist.rs valid_selection: `>=` → `>`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'tags.len() - 1' src/popups/taglist.rs && ! grep -qF 'lines().len() - 1' src/popups/blame_file.rs && ! grep -qF 'file_blame.lines()[selected]' src/popups/blame_file.rs && grep -qF 'self.remote_names.len() > self.selection as usize' src/popups/remotelist.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5G: Branch List Status Error Instead of Panic

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5G: Return the working-dir status error from switch_to_selected_branch (shown as an error popup by STEP 5A's boundary) instead of panicking, and guard its unchecked branch index.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/branchlist.rs
READ_ONLY_REFS:
  - src/popups/branchlist.rs:580-615 (`fn switch_to_selected_branch(&mut self) -> Result<()>`: `sync::status::get_status(..).expect("Could not get status");` then `let selected_branch = &self.branches[self.selection as usize];`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qF 'internal event failed' src/app.rs

[MUTATION_SPEC]
1. branchlist.rs:590: `.expect("Could not get status");` → `?;`.
2. branchlist.rs switch_to_selected_branch: `let selected_branch = &self.branches[self.selection as usize];` → `let Some(selected_branch) = self.branches.get(self.selection as usize) else { return Ok(()); };`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'expect("Could not get status")' src/popups/branchlist.rs && grep -qF 'self.branches.get(self.selection as usize)' src/popups/branchlist.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5H: Cancelling Credentials Cancels Push and Push-Tags

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5H: Pressing Esc on the credential prompt during push or push-tags closes the popup instead of pushing with empty credentials.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/push.rs
  - src/popups/push_tags.rs
READ_ONLY_REFS:
  - src/popups/push.rs:314-333 (`if self.input_cred.get_cred().is_complete() || !self.input_cred.is_visible() { self.push_to_remote(..)?; self.input_cred.hide(); }`)
  - src/popups/push_tags.rs:236-255 (same shape, `self.push_to_remote(Some(..))?`)
  - src/components/cred.rs hide() (STEP 4J): Esc hides the prompt and clears the credentials, so after Esc `is_complete()` is false and `is_visible()` is false
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qE '\bpub fn delete_remote_branch\(' src/popups/push.rs

[MUTATION_SPEC]
1. push.rs and push_tags.rs, in the cred-visible branch: split the condition —
					if self.input_cred.get_cred().is_complete() {
						<existing push_to_remote call>?;
						self.input_cred.hide();
					} else if !self.input_cred.is_visible() {
						// credential prompt cancelled: don't push
						self.hide();
					}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF '|| !self.input_cred.is_visible()' src/popups/push.rs && ! grep -qF '|| !self.input_cred.is_visible()' src/popups/push_tags.rs && grep -qF "credential prompt cancelled: don't push" src/popups/push.rs && grep -qF "credential prompt cancelled: don't push" src/popups/push_tags.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5I: Cancelling Credentials and Preflight Errors in Pull and Fetch

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5I: Esc on the pull/fetch credential prompt closes the popup instead of fetching with empty credentials, and a preflight error (no remote, no upstream) closes the popup instead of leaving an un-closable modal.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/pull.rs
  - src/popups/fetch.rs
READ_ONLY_REFS:
  - src/popups/pull.rs:70-87 (`pub fn fetch(&mut self, branch: String) -> Result<()>`: `self.show()?;` then `need_username_password_for_fetch(..)?` and the rest), pull.rs:261-273 (cred branch `is_complete() || !self.input_cred.is_visible()` → `self.fetch_from_remote(..)?`)
  - src/popups/fetch.rs:62-80 (`pub fn fetch(&mut self) -> Result<()>`: `self.show()?;` then `need_username_password(..)?`), fetch.rs:174-185 (same cred condition → `self.fetch_all(..)`)
  - Neither popup handles exit_popup itself, so once visible with nothing pending the user can't close it. app.rs:830 and :838 already turn their Err into an error popup.
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qF "credential prompt cancelled: don't push" src/popups/push.rs

[MUTATION_SPEC]
1. pull.rs and fetch.rs cred branch: same split as STEP 5H — `if self.input_cred.get_cred().is_complete() { <existing call>; self.input_cred.hide(); } else if !self.input_cred.is_visible() { // credential prompt cancelled: don't fetch` + `self.hide(); }`.
2. pull.rs `pub fn fetch`: keep `self.branch = branch; self.show()?;`, move the rest into a private `fn start(&mut self) -> Result<()>`, and end with
		let result = self.start();
		if result.is_err() {
			self.hide();
		}
		result
3. fetch.rs `pub fn fetch`: same pattern (private `fn start(&mut self) -> Result<()>` holding everything after `self.show()?;`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF '|| !self.input_cred.is_visible()' src/popups/pull.rs && ! grep -qF '|| !self.input_cred.is_visible()' src/popups/fetch.rs && grep -qF "credential prompt cancelled: don't fetch" src/popups/pull.rs && grep -qF "credential prompt cancelled: don't fetch" src/popups/fetch.rs && grep -qE '\bfn start\(&mut self\) -> Result<\(\)>' src/popups/pull.rs && grep -qE '\bfn start\(&mut self\) -> Result<\(\)>' src/popups/fetch.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5J: Reset and Checkout Popups Open on the Safe Option

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5J: Every time the reset popup or the checkout-option popup opens, start on the non-destructive choice (Soft reset / keep local changes) instead of whatever was picked last, including Hard or discard-all.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/reset.rs
  - src/popups/checkout_option.rs
READ_ONLY_REFS:
  - src/popups/reset.rs:60 (`kind: ResetType::Soft,` in new), :112-118 (`pub fn open(&mut self, id: CommitId) -> Result<()> { self.show()?; self.commit = Some(id); Ok(()) }`)
  - src/popups/checkout_option.rs:44 (`option: CheckoutOptions::KeepLocalChanges,` in new), :80-86 (`pub fn open(&mut self, branch: BranchInfo) -> Result<()> { self.show()?; self.branch = Some(branch); Ok(()) }`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't add confirm dialogs here (that's P2-08, a later phase).

[PRE_GATE]
true

[MUTATION_SPEC]
1. reset.rs open: add `self.kind = ResetType::Soft;` before `self.show()?;`.
2. checkout_option.rs open: add `self.option = CheckoutOptions::KeepLocalChanges;` before `self.show()?;`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(grep -cF 'self.kind = ResetType::Soft;' src/popups/reset.rs)" = 1 && test "$(grep -cF 'self.option = CheckoutOptions::KeepLocalChanges;' src/popups/checkout_option.rs)" = 1

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5K: File Discard Prompt Names the File and Warns About Untracked Files

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5K: The "Reset" confirmation for discarding a file or folder names the path and says untracked files are deleted permanently (sync::reset_workdir removes untracked files with force).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/confirm.rs
  - src/strings.rs
READ_ONLY_REFS:
  - src/strings.rs:202-204 (`pub fn confirm_msg_reset() -> String { "confirm file reset?".to_string() }`; its only caller is confirm.rs:133)
  - src/popups/confirm.rs:131-134 (`Action::Reset(_) => (strings::confirm_title_reset(), strings::confirm_msg_reset(),),`)
  - src/queue.rs:38-41 (`pub struct ResetItem { pub path: String }`)
  - asyncgit/src/sync/reset.rs:30-37 (reset_workdir: checkout with `.remove_untracked(true).force()`)
  - src/strings.rs:1946 (`mod tests`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
1. strings.rs: change the signature to `pub fn confirm_msg_reset(path: &str) -> String` returning
	format!("discard changes to '{path}'?\nuntracked files are deleted permanently and can't be recovered.")
2. confirm.rs: `Action::Reset(_) =>` → `Action::Reset(item) =>` and pass `&item.path` to `strings::confirm_msg_reset`.
3. Test, in strings.rs's tests module:
	#[test]
	fn test_confirm_msg_reset_names_path() {
		let msg = confirm_msg_reset("src/main.rs");
		assert!(msg.contains("'src/main.rs'"));
		assert!(msg.contains("deleted permanently"));
	}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE 'pub fn confirm_msg_reset\(path: &str\)' src/strings.rs && ! grep -qF '"confirm file reset?"' src/strings.rs && grep -qF 'Action::Reset(item)' src/popups/confirm.rs && grep -qE '\bfn test_confirm_msg_reset_names_path\b' src/strings.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 5L: Tighten an Existing Trace Log to 0600

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 5L: When the `-l` trace log already exists, set its mode to 0600 too (STEP 4I's `OpenOptions::mode` only applies when the file is created).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/args.rs
READ_ONLY_REFS:
  - src/args.rs `fn open_log_file(path: &Path) -> Result<File>` (STEP 4I, 08f7022b): symlink check, then `OpenOptions` with `.mode(0o600)` under `#[cfg(unix)]`, then `Ok(options.open(path)?)`
  - src/args.rs tests module: test_open_log_file_mode_0600, test_open_log_file_refuses_symlink
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qE '\bfn open_log_file\(' src/args.rs

[MUTATION_SPEC]
1. open_log_file: open into `let file = options.open(path)?;`, then under `#[cfg(unix)]` call `file.set_permissions(fs::Permissions::from_mode(0o600))?;` (import `std::os::unix::fs::PermissionsExt` in that block), then `Ok(file)`.
2. Test:
	#[cfg(unix)]
	#[test]
	fn test_open_log_file_tightens_existing_mode() {
		use std::os::unix::fs::PermissionsExt;
		let dir = tempfile::tempdir().unwrap();
		let path = dir.path().join("gitui.log");
		fs::write(&path, "old").unwrap();
		fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
		drop(open_log_file(&path).unwrap());
		assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
	}

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'Permissions::from_mode(0o600)' src/args.rs && grep -qE '\bfn test_open_log_file_tightens_existing_mode\b' src/args.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

## Phase 6: Modal flow and stuck states (high-severity usability)

Same conventions as Phase 5: snippets show intent and shape; where clippy (`all, pedantic, nursery`) rejects a shape, use the form clippy suggests and keep the behavior. Markers are short fixed strings. A **modal popup** is one that, while visible, must consume every key event it receives (return `EventState::Consumed`) so nothing leaks to the tabs or popups under it.

### STEP 6A: Popup Event Order Matches Draw Order

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6A: Make the event order of popups the exact reverse of their draw order, so the popup drawn on top always gets keys first, and stop tab/options shortcuts firing underneath an open popup.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
READ_ONLY_REFS:
  - src/app.rs:506-546 (`accessors!(self, [ log_search_popup, fuzzy_find_popup, msg_popup, ... help_popup, revlog, status_tab, files_tab, stashing_tab, stashlist_tab ])` — event order: first entry gets events first, see event_pump in src/components/mod.rs:142-153)
  - src/app.rs:548-582 (`setup_popups!(self, [ commit_popup, stashmsg_popup, help_popup, ..., confirm_popup, msg_popup, goto_line_popup ])` — draw order: first is drawn first, i.e. at the bottom)
  - src/app.rs:316-368 (App::event key chain: tab_toggle, tab_toggle_reverse, tab_status/log/files/stashing/stashes via `self.switch_tab(k)?`, cmd_bar_toggle, open_options)
  - `fn any_popup_visible(&self) -> bool` is generated by setup_popups! (src/components/mod.rs:97-104)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change the setup_popups! (draw) order; don't add or remove popups.

[PRE_GATE]
true

[MUTATION_SPEC]
1. app.rs accessors!: replace the popup part of the list with the exact reverse of the setup_popups! list, followed by the five tabs unchanged:
	goto_line_popup, msg_popup, confirm_popup, options_popup, fetch_popup, pull_popup, push_tags_popup, push_popup, log_search_popup, fuzzy_find_popup, revision_files_popup, rename_branch_popup, create_branch_popup, checkout_option_popup, reset_popup, tags_popup, submodule_popup, update_remote_url_popup, rename_remote_popup, create_remote_popup, remotes_popup, select_branch_popup, tag_commit_popup, external_editor_popup, file_revlog_popup, blame_file_popup, compare_commits_popup, inspect_commit_popup, help_popup, stashmsg_popup, commit_popup,
	revlog, status_tab, files_tab, stashing_tab, stashlist_tab
   Add a comment above it: `// event order: reverse of the draw order in setup_popups! below (topmost popup first)`.
2. App::event: before the key chain, `let popup_open = self.any_popup_visible();` and require `!popup_open` in the conditions for tab_toggle, tab_toggle_reverse, the five tab_* switch keys and open_options (cmd_bar_toggle stays allowed). With a popup open those keys do nothing here.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'event order: reverse of the draw order' src/app.rs && grep -qF 'let popup_open = self.any_popup_visible();' src/app.rs && test "$(grep -cF '!popup_open' src/app.rs)" -ge 4

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6B: Modal Popups Consume Their Keys

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6B: Stop the revision-files, tag-list and inspect-commit popups from passing keys through to whatever is underneath while they are open.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/revision_files.rs
  - src/popups/taglist.rs
  - src/popups/inspect_commit.rs
READ_ONLY_REFS:
  - src/popups/revision_files.rs:123-145 (event: on exit_popup calls `self.hide_stacked(false)` but doesn't return; then `let res = self.files.event(event)?; ... return Ok(res);` — returns NotConsumed for keys the files component ignores)
  - src/popups/taglist.rs:228-260 (delete_tag / select_tag branches: `self.selected_tag().map_or(Ok(EventState::NotConsumed), ...)` — with no tags the key leaks)
  - src/popups/inspect_commit.rs:174-192 (open_file_tree branch: `return Ok(EventState::NotConsumed);` when `open_request` is None)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the `hide_stacked(true)` logic in revision_files (it stacks the popup when the files component hid itself).

[PRE_GATE]
grep -qF 'event order: reverse of the draw order' src/app.rs

[MUTATION_SPEC]
1. revision_files.rs event: after `self.hide_stacked(false);` in the exit_popup branch, `return Ok(EventState::Consumed);`. At the end of the visible branch, keep the `hide_stacked(true)` check and return `Ok(EventState::Consumed)` instead of `Ok(res)`.
2. taglist.rs: in the delete_tag and select_tag branches, the `map_or` default becomes `Ok(EventState::Consumed)`.
3. inspect_commit.rs: the `return Ok(EventState::NotConsumed);` in the open_file_tree branch becomes `return Ok(EventState::Consumed);`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'return Ok(res);' src/popups/revision_files.rs && ! grep -qF 'Ok(EventState::NotConsumed),' src/popups/taglist.rs && ! grep -qF 'return Ok(EventState::NotConsumed);' src/popups/inspect_commit.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6C: Stash List Keys, Fuzzy Finder Navigation, Tab-Switch Refresh

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6C: The stash list consumes the keys it acts on; the fuzzy finder's Up/Down move the selection instead of being re-handled (and reset) by its text input; jumping to the Status tab refreshes it; fuzzy-file selection goes only to the view that opened the finder.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tabs/stashlist.rs
  - src/popups/fuzzy_find.rs
  - src/app.rs
READ_ONLY_REFS:
  - src/tabs/stashlist.rs:195-221 (after `self.list.event(ev)?`: enter → pop_stash, stash_apply, stash_drop, stash_open → inspect; then always `Ok(EventState::NotConsumed)`)
  - src/popups/fuzzy_find.rs:336-361 (event: exit/enter → `self.hide()`, popup_down/popup_up → `move_selection`, then always `self.find_text.event(event)?` → `update_query()` which resets `self.selection = 0`); fuzzy_find.rs:371-373 (`fn hide(&mut self) { self.visible = false; }`)
  - src/app.rs:825 (`InternalEvent::TabSwitchStatus => self.set_tab(0)?,` — no NeedsUpdate flags, unlike TabSwitch at :826-829)
  - src/app.rs:898-915 (FuzzyFinderChanged with FuzzyFinderTarget::Files updates both `self.files_tab` and `self.revision_files_popup`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change the accessors!/setup_popups! lists (STEP 6A).

[PRE_GATE]
grep -qF 'event order: reverse of the draw order' src/app.rs

[MUTATION_SPEC]
1. stashlist.rs: each matched key branch (enter, stash_apply, stash_drop, stash_open) returns `Ok(EventState::Consumed)` after its action.
2. fuzzy_find.rs event: when the key matched exit_popup/enter or popup_down/popup_up, `return Ok(EventState::Consumed);` right after handling it, so `find_text` only sees other keys.
3. fuzzy_find.rs hide(): also call `self.find_text.hide();`.
4. app.rs TabSwitchStatus: `=> { self.set_tab(0)?; flags.insert(NeedsUpdate::ALL); }`.
5. app.rs FuzzyFinderChanged, Files target: if `self.revision_files_popup.is_visible()` update only the popup, else only `self.files_tab`. Put the comment `// fuzzy file selection goes only to the view that opened the finder` above it.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(grep -cF 'return Ok(EventState::Consumed);' src/tabs/stashlist.rs)" -ge 4 && grep -qF 'self.find_text.hide();' src/popups/fuzzy_find.rs && ! grep -qF 'InternalEvent::TabSwitchStatus => self.set_tab(0)?,' src/app.rs && grep -qF 'goes only to the view that opened the finder' src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6D: Panes Come Back After Blame or File History

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6D: When a tab's file tree hides itself to open blame or file-history (a back-channel the popups use to stack themselves), the owning tab shows it again, so the Files, Status and Stashing panes don't stay blank after the popup closes.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tabs/files.rs
  - src/components/changes.rs
  - src/tabs/stashing.rs
READ_ONLY_REFS:
  - src/components/revision_files.rs:486-497 (`if self.blame() { self.hide(); ... }`, `if self.file_history() { self.hide(); ... }`) and src/components/status_tree.rs:320, :485 (`self.hide();` before queuing OpenPopup)
  - Popups that rely on this hide to stack themselves and must keep it: src/popups/revision_files.rs:134-139, src/components/commit_details/mod.rs:198-205
  - src/tabs/files.rs:95-101 (FilesTab::event: `return self.files.event(ev);`)
  - src/components/changes.rs:247-250 (ChangesComponent::event: `if self.files.event(ev)?.is_consumed() { return Ok(EventState::Consumed); }`; used by the Status tab for the working-dir and index trees)
  - src/tabs/stashing.rs (the `index: StatusTreeComponent` field; its event handler forwards to `self.index`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't remove the `self.hide()` calls in revision_files.rs/status_tree.rs (the popups need them).

[PRE_GATE]
true

[MUTATION_SPEC]
1. files.rs FilesTab::event: `let res = self.files.event(ev)?; if !self.files.is_visible() { self.files.show()?; } return Ok(res);` (comment: `// the tree hides itself to open blame/history popups; the tab keeps it shown`).
2. changes.rs ChangesComponent::event: after a consumed `self.files.event(ev)?`, `if !self.files.is_visible() { self.files.show()?; }` before returning Consumed (same comment).
3. stashing.rs: in the event handler, after forwarding to `self.index`, `if self.is_visible() && !self.index.is_visible() { self.index.show()?; }` (same comment).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'the tab keeps it shown' src/tabs/files.rs && grep -qF 'the tab keeps it shown' src/components/changes.rs && grep -qF 'the tab keeps it shown' src/tabs/stashing.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6E: Search and Highlighting Finish While a Tab Is Hidden

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6E: Process the log search's CommitFilter notification and the Files tab's async (syntax-highlighting) notifications even while their tab is hidden, so switching tabs mid-search or mid-highlight doesn't leave them stuck at "Searching" / "(0%)".

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tabs/revlog.rs
  - src/tabs/files.rs
READ_ONLY_REFS:
  - src/tabs/revlog.rs:153-170 (`pub fn update_git(&mut self, ev)`: `if self.visible { match ev { ... AsyncGitNotification::CommitFilter => { self.update_search_state(); } ... } }`)
  - src/tabs/files.rs:51-59 (`pub fn update_async(&mut self, ev: AsyncNotification)`: `if self.is_visible() { self.files.update(ev)?; }`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Other notification arms in revlog keep their visibility gate.

[PRE_GATE]
grep -qF 'the tab keeps it shown' src/tabs/files.rs

[MUTATION_SPEC]
1. revlog.rs update_git: handle `AsyncGitNotification::CommitFilter` before the `if self.visible` gate (call `self.update_search_state();` and return Ok(())), and remove its arm from the gated match. Comment above it: `// search results must land even while the tab is hidden`.
2. files.rs update_async: drop the `if self.is_visible()` gate and always call `self.files.update(ev)?;` (comment: `// async results must land even while the tab is hidden`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'async results must land even while the tab is hidden' src/tabs/files.rs && grep -qF 'search results must land even while the tab is hidden' src/tabs/revlog.rs && test "$(grep -cF 'AsyncGitNotification::CommitFilter' src/tabs/revlog.rs)" = 1

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6F: File Tree Keeps a Valid Selection

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6F: FileTree::select_file keeps the current selection when the path isn't found (instead of clearing it and breaking keyboard navigation), re-reveals a re-selected file, recalculates the visual selection after collapse/expand, and collapsing a folder recursively no longer collapses the next sibling folder.

[SCOPE_LOCK]
ALLOWED_FILES:
  - filetreelist/src/filetree.rs
  - filetreelist/src/filetreeitems.rs
READ_ONLY_REFS:
  - filetreelist/src/filetree.rs:180-197 (`pub fn select_file(&mut self, path: &Path) -> bool`: `let new_selection = ...position(..)`; `if new_selection == self.selection { return false; }`; `self.selection = new_selection;` (None on a miss); show_element; recompute visual_selection)
  - filetreelist/src/filetree.rs:69-75 (collapse_but_root), :106-117 (collapse_recursive, expand_recursive) — none recompute `self.visual_selection`
  - filetreelist/src/filetreeitems.rs:129-152 (collapse: in the loop, `if recursive && item.kind().is_path() { item.collapse_path(); }` runs before `if item_path.starts_with(&path) { item.hide(); } else { break; }`, so the first non-descendant folder gets collapsed too)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep select_file's `bool` return meaning "selection changed".

[PRE_GATE]
true

[MUTATION_SPEC]
1. filetree.rs select_file: on a miss (`position` is None) return false and leave `self.selection` unchanged. On a hit, always call `self.items.show_element(idx)` and recompute `self.visual_selection`, then return whether the selection changed.
2. filetree.rs: in collapse_but_root, collapse_recursive and expand_recursive, add `self.visual_selection = self.calc_visual_selection();` after the change.
3. filetreeitems.rs collapse: move the `if recursive && item.kind().is_path() { item.collapse_path(); }` inside the `if item_path.starts_with(&path)` branch (before `item.hide()`).
4. Tests:
   - filetree.rs tests: `test_select_file_miss_keeps_selection` — tree from `["a/b.txt", "c.txt"]`, `select_file(Path::new("c.txt"))` → true; `select_file(Path::new("missing.txt"))` → false; `selected_file()` still `c.txt`.
   - filetreeitems.rs tests: `test_collapse_recursive_keeps_sibling` — items from `["a/x/1.txt", "b/2.txt"]`, collapse the index of `a` with `recursive = true`, assert folder `b` is still expanded (not collapsed) and `b/2.txt` is visible.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE '\bfn test_select_file_miss_keeps_selection\b' filetreelist/src/filetree.rs && grep -qE '\bfn test_collapse_recursive_keeps_sibling\b' filetreelist/src/filetreeitems.rs && test "$(grep -cF 'self.visual_selection = self.calc_visual_selection();' filetreelist/src/filetree.rs)" -ge 4

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6G: Stashing Tab Honors the Untracked Toggle

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6G: The Stashing tab's file list hides untracked files when "stash untracked" is off, and the toggle survives switching tabs instead of resetting from git config on every show.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tabs/stashing.rs
READ_ONLY_REFS:
  - src/tabs/stashing.rs:71-80 (`pub fn update(&self)`: `//TODO: support options` then `.fetch(&StatusParams::new(StatusType::Both, None))?;`)
  - src/tabs/stashing.rs:258-273 (show(): re-derives `self.options.stash_untracked = !config_untracked_files.include_none();` on every show)
  - asyncgit StatusParams::new(status_type: StatusType, config: Option<ShowUntrackedFilesConfig>) (asyncgit/src/status.rs:32-40); ShowUntrackedFilesConfig::{No, Normal, All} (asyncgit/src/sync/config.rs:14-22). `None` means "use the repo's status.showUntrackedFiles".
  - keep_index doesn't change what gets stashed (git stashes everything and keeps the index), so the list stays the same for it.
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qF 'the tab keeps it shown' src/tabs/stashing.rs

[MUTATION_SPEC]
1. update(): `let untracked = (!self.options.stash_untracked).then_some(ShowUntrackedFilesConfig::No);` and fetch with `StatusParams::new(StatusType::Both, untracked)`. Remove the `//TODO: support options` comment. Import ShowUntrackedFilesConfig from asyncgit::sync.
2. Add a field `options_initialized: bool` (false in new). In show(), derive `stash_untracked` from config only when `!self.options_initialized`, then set it to true.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'TODO: support options' src/tabs/stashing.rs && grep -qF 'then_some(ShowUntrackedFilesConfig::No)' src/tabs/stashing.rs && grep -qF 'options_initialized' src/tabs/stashing.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6H: REMOTES Flag, Branch List Refresh and Truncation

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6H: Give NeedsUpdate::REMOTES its own bit (it was ALL|BRANCHES), refresh the branch list after a fetch, drop every `*/HEAD` remote branch, and actually truncate long commit messages and submodule paths before appending "...".

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/queue.rs
  - src/popups/branchlist.rs
  - src/popups/submodules.rs
READ_ONLY_REFS:
  - src/queue.rs:20-34 (`const REMOTES = 0b1001;` next to ALL = 0b001 and BRANCHES = 0b1000)
  - src/popups/branchlist.rs:320-326 (`.position(|b| b.name.ends_with("/HEAD")).map(|idx| self.branches.remove(idx));` — removes only the first)
  - src/popups/branchlist.rs:332-341 (update_git: `if self.is_visible() && ev == AsyncGitNotification::Push {`)
  - src/popups/branchlist.rs:505-509 (`commit_message.unicode_truncate(commit_message_length.saturating_sub(THREE_DOTS_LENGTH));` — return value (truncated &str, width) is discarded; compare the branch_name code just below, which uses `.0`)
  - src/popups/submodules.rs:363-367 (same discarded `module_path.unicode_truncate(..)`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
1. queue.rs: `const REMOTES = 0b1001;` → `const REMOTES = 0b1_0000;`.
2. branchlist.rs update_branches: replace the position/remove with `self.branches.retain(|b| !b.name.ends_with("/HEAD"));` (still only when `!self.local`).
3. branchlist.rs update_git: refresh on `AsyncGitNotification::Push | AsyncGitNotification::Fetch` (use `matches!`).
4. branchlist.rs commit message: `commit_message = commit_message.unicode_truncate(..).0.to_string();` then append THREE_DOTS.
5. submodules.rs: `module_path = module_path.unicode_truncate(..).0.to_string();` then append THREE_DOTS.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'const REMOTES = 0b1_0000;' src/queue.rs && grep -qF 'retain(|b| !b.name.ends_with("/HEAD"))' src/popups/branchlist.rs && grep -qF 'AsyncGitNotification::Fetch' src/popups/branchlist.rs && grep -qF 'commit_message = commit_message' src/popups/branchlist.rs && grep -qF 'module_path = module_path' src/popups/submodules.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6I: Show Fetch Errors

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6I: Surface a failed fetch (bad credentials, unreachable remote) as an error popup instead of closing the fetch popup silently.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/fetch_job.rs
  - src/popups/fetch.rs
READ_ONLY_REFS:
  - asyncgit/src/fetch_job.rs:13-68 (`enum JobState { Request(Option<BasicAuthCredential>), Response(Result<()>) }`, `pub struct AsyncFetchJob { state: Arc<Mutex<Option<JobState>>>, repo }`; run() stores `JobState::Response(result)` and nothing reads it)
  - src/popups/fetch.rs:107-118 (update_git → update(): `self.pending = self.async_fetch.is_pending(); ... if !self.pending { self.hide(); ...`)
  - AsyncSingleJob::take_last(&self) -> Option<J> (asyncgit/src/asyncjob/mod.rs:107)
  - src/popups/fetch.rs has `queue: Queue`; InternalEvent::ShowErrorMsg(String)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep AsyncFetchJob::new's signature.

[PRE_GATE]
true

[MUTATION_SPEC]
1. fetch_job.rs: add
	/// the fetch's error message, once the job has finished with an error
	pub fn error(&self) -> Option<String> {
		let state = self.state.lock().ok()?;
		match state.as_ref()? {
			JobState::Response(Err(e)) => Some(e.to_string()),
			_ => None,
		}
	}
2. fetch.rs update(): when `!self.pending`, before hiding: `if let Some(err) = self.async_fetch.take_last().and_then(|job| job.error()) { self.queue.push(InternalEvent::ShowErrorMsg(format!("fetch failed:\n{err}"))); }`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE 'pub fn error\(&self\) -> Option<String>' asyncgit/src/fetch_job.rs && grep -qF 'fetch failed:' src/popups/fetch.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 6J: Blame Errors Stop the Spinner

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 6J: When blaming a file fails, show the error and close the blame popup, instead of logging it and re-requesting forever behind a spinner.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/blame.rs
  - src/popups/blame_file.rs
READ_ONLY_REFS:
  - asyncgit/src/blame.rs:33-40 (`pub struct AsyncBlame { current, last, sender, pending, repo }`), :107-125 (spawned task: `Err(err) => { log::error!("get_blame_helper error: {err}"); true }` — notifies but leaves `last` unchanged)
  - asyncgit/src/blame.rs:58-64 (`pub fn last(&self) -> Result<Option<(BlameParams, FileBlame)>>`)
  - src/popups/blame_file.rs:443-482 (update(): in BlameProcess::GettingBlame, if `last()` doesn't match `params` it calls `async_blame.request(params.clone())?` again → endless loop on a persistent error)
  - src/popups/blame_file.rs:89 (`queue: Queue`), :379 (`fn hide_stacked(&mut self, stack: bool)`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep AsyncBlame's existing pub fns.

[PRE_GATE]
true

[MUTATION_SPEC]
1. blame.rs: add a field `last_error: Arc<Mutex<Option<String>>>` (init `Arc::new(Mutex::new(None))`); clone it into the spawned task and, in the `Err(err)` arm, store `err.to_string()` in it (keep the log line). Add
	/// takes the error of the last failed blame, if any
	pub fn take_last_error(&self) -> Result<Option<String>> {
		Ok(self.last_error.lock()?.take())
	}
2. blame_file.rs update(): inside the GettingBlame branch, first check `if let Some(err) = async_blame.take_last_error()? { self.queue.push(InternalEvent::ShowErrorMsg(format!("blame failed:\n{err}"))); self.hide_stacked(false); return Ok(()); }` (restructure to satisfy the borrow checker: read the error before calling self methods).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE 'pub fn take_last_error\(&self\)' asyncgit/src/blame.rs && grep -qF 'last_error' asyncgit/src/blame.rs && grep -qF 'blame failed:' src/popups/blame_file.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

## Phase 7: Stuck and wrong states

Same conventions as Phases 5–6: snippets show intent and shape; follow clippy's preferred form where it rejects one; markers are short fixed strings.

### STEP 7A: Bad Tab Index, Typechange Symbol, Key Symbol Errors

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7A: A persisted tab index out of range falls back to the Status tab instead of failing every draw; type-changed files show `T`; a broken key_symbols.ron is logged instead of silently ignored.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/options.rs
  - src/components/status_tree.rs
  - src/keys/symbols.rs
READ_ONLY_REFS:
  - src/options.rs:61-63 (`pub const fn current_tab(&self) -> usize { self.data.tab }`); src/app.rs:290-297 draws tabs 0..=4 and hits `_ => bail!("unknown tab")` for anything else
  - src/components/status_tree.rs:141-150 (item_status_char: `StatusItemType::Typechange => ' ',`)
  - src/keys/symbols.rs:55-63 (`KeySymbolsFile::read_file(file).unwrap_or_default();`); compare src/keys/key_list.rs:235-246, which logs `KeysList parse error`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep the options file format.

[PRE_GATE]
true

[MUTATION_SPEC]
1. options.rs current_tab: return `self.data.tab` when it is `<= 4` (the five tabs), else `0`. Add a `// tabs 0..=4 exist; an older or hand-edited options file may hold more` comment.
2. status_tree.rs: `StatusItemType::Typechange => ' ',` → `StatusItemType::Typechange => 'T',`.
3. symbols.rs init: replace `.unwrap_or_default()` with `.unwrap_or_else(|e| { log::error!("KeySymbols parse error: {e}"); KeySymbolsFile::default() })`.
4. Test, in options.rs (add `#[cfg(test)] mod tests` if absent, using the existing `test_env()` constructor at options.rs:35-42): set `data.tab = 7` and assert `current_tab() == 0`; set `data.tab = 3` and assert `current_tab() == 3`. Name it `test_current_tab_out_of_range`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF "StatusItemType::Typechange => 'T'," src/components/status_tree.rs && grep -qF 'KeySymbols parse error' src/keys/symbols.rs && ! grep -qF 'read_file(file).unwrap_or_default()' src/keys/symbols.rs && grep -qE '\bfn test_current_tab_out_of_range\b' src/options.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7B: Diff Selection, Emptiness and Empty Line Discards

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7B: Shift+Down in the diff no longer selects one line past the end; the diff exposes whether it has content; discarding lines with nothing selected doesn't open a "discard 0 lines?" prompt.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/diff.rs
READ_ONLY_REFS:
  - src/components/diff.rs:75-88 (`Selection::modify(&mut self, direction, max: usize)`: Down → `cmp::min(old_end + 1, max)`), :274-278 (`fn modify_selection`: `self.selection.modify(direction, self.lines_count());` — passes the line *count*, so the end can reach an index one past the last line), :224-227 (move_selection uses `diff.lines.saturating_sub(1)` as max)
  - src/components/diff.rs:265-267 (`fn lines_count(&self) -> usize`)
  - src/components/diff.rs:562-569 (`fn reset_lines(&self)`: always queues `Action::ResetLines(path, self.selected_lines())`), :593 (`fn selected_lines(&self) -> Vec<DiffLinePosition>`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
1. modify_selection: pass `self.lines_count().saturating_sub(1)` as the max.
2. Add `pub fn is_empty(&self) -> bool { self.lines_count() == 0 }` to DiffComponent (make it `const` only if clippy asks).
3. reset_lines: `let lines = self.selected_lines(); if lines.is_empty() { return; }` then queue the action with `lines`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'self.lines_count().saturating_sub(1)' src/components/diff.rs && grep -qE 'pub (const )?fn is_empty\(&self\) -> bool' src/components/diff.rs && grep -qF 'if lines.is_empty() {' src/components/diff.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7C: Status Tab Focus, Fetch and Push Availability

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7C: When the diff the Status tab focused goes empty (last hunk staged), focus returns to the file list; fetch is offered whenever a fetch remote exists (no upstream needed); push isn't offered on a detached HEAD; remotes are re-checked on every update.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tabs/status.rs
READ_ONLY_REFS:
  - src/tabs/status.rs:458-482 (`fn update_status`: re-sets items, `self.update_diff()?;`, then the git_action_executed focus fallback for WorkDir/Stage only)
  - src/tabs/status.rs:69 (`diff_target: DiffTarget`), :332-352 (`fn switch_focus(&mut self, f: Focus) -> Result<bool>`)
  - src/tabs/status.rs:384-400 (`pub fn update(&mut self)`), :417-428 (`fn check_remotes(&mut self)`, today only run on AsyncGitNotification::Branches and in show())
  - src/tabs/status.rs:612-624 (`fn can_push`: `is_none_or(|state| state.ahead > 0) && has_remote_for_push` — a detached HEAD has no branch state, so push is offered; `const fn can_fetch`: `has_remote_for_fetch && self.git_branch_state.is_some()` — fetch is blocked without an upstream)
  - src/tabs/status.rs:884-896 (fetch and pull keys both gated by can_fetch)
  - DiffComponent::is_empty (STEP 7B); `self.git_branch_name.last()` is the HEAD shorthand, which is `"HEAD"` when detached (asyncgit/src/sync/branch/mod.rs:31-45)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
grep -qE 'pub (const )?fn is_empty\(&self\) -> bool' src/components/diff.rs

[MUTATION_SPEC]
1. update_status: at the end, `if self.focus == Focus::Diff && self.diff.is_empty() { self.switch_focus(if self.diff_target == DiffTarget::Stage { Focus::Stage } else { Focus::WorkDir })?; }`.
2. update(): call `self.check_remotes();` (inside the visible branch).
3. can_fetch → `self.remotes.has_remote_for_fetch` only. Add `fn can_pull(&self) -> bool` with the old condition (`has_remote_for_fetch && git_branch_state.is_some()`) and use it for the pull key and pull command hint; the fetch key and hint use can_fetch.
4. can_push: also require `self.git_branch_name.last().is_some_and(|name| name != "HEAD")` (comment `// detached HEAD: nothing to push to`).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'self.diff.is_empty()' src/tabs/status.rs && grep -qE '\bfn can_pull\(&self\)' src/tabs/status.rs && grep -qF 'detached HEAD: nothing to push to' src/tabs/status.rs && ! grep -A3 -F 'fn can_fetch' src/tabs/status.rs | grep -qF 'git_branch_state'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7D: Revlog Esc, Command Hints, Force-Push Branch Name

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7D: Esc in the log closes the commit details pane when no search is active; the Quit hint shows the real quit key; the diff Home/End hint lists only Home/End; the force-push confirm shows the full branch name.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tabs/revlog.rs
  - src/strings.rs
  - src/popups/confirm.rs
READ_ONLY_REFS:
  - src/tabs/revlog.rs:467-477 (exit_popup branch: cancels/clears search, always `return Ok(EventState::Consumed)`; never closes details), :464 (`self.commit_details.toggle_visible()?;` on enter)
  - src/strings.rs:1324-1333 (`pub fn quit`: `"Quit [{}]"` with `key_config.keys.exit` only; the quit key is `key_config.keys.quit`, used by App::check_quit)
  - src/strings.rs:754-768 (`pub fn diff_home_end`: "Jump up/down [{},{},{},{}]" with home, end, move_up, move_down; diff.rs only jumps on home/end)
  - src/popups/confirm.rs:188-196 (ForcePush: `branch.rsplit('/').next().expect(...)` — `feat/login` shows as `login`; the action carries the branch shorthand from src/tabs/status.rs:567-570)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
1. revlog.rs exit_popup branch: add a final `else if self.commit_details.is_visible() { self.commit_details.toggle_visible()?; self.update()?; }` after the two search branches. Comment above it: `// Esc closes the details pane when no search is active`.
2. strings.rs quit: `"Quit [{}/{}]"` with `key_config.get_hint(key_config.keys.quit)` and `key_config.get_hint(key_config.keys.exit)`.
3. strings.rs diff_home_end: `"Jump up/down [{},{}]"` with home and end only.
4. confirm.rs ForcePush: pass `branch` itself (strip a leading `refs/heads/` if present: `branch.strip_prefix("refs/heads/").unwrap_or(branch)`), removing the rsplit/expect.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'Esc closes the details pane when no search is active' src/tabs/revlog.rs && grep -qF '"Quit [{}/{}]"' src/strings.rs && grep -qF '"Jump up/down [{},{}]"' src/strings.rs && ! grep -qF 'There was no / in the head reference' src/popups/confirm.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7E: Single-Line Inputs Ignore Multi-Line Keys; Vim Keymap Collision

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7E: Single-line and password text inputs no longer insert a Tab or swallow Ctrl+n/Ctrl+p/Up/Down (so popups bound to popup_down/popup_up still get them), the character counter counts characters not bytes, and the vim example keymap no longer binds status_reset_item to the undo-commit key.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/textinput.rs
  - vim_style_key_config.ron
READ_ONLY_REFS:
  - src/components/textinput.rs:27 (`pub enum InputType`), :51 (`input_type: InputType`), :263 (`fn process_inputs(ta: &mut TextArea<'_>, input: &Input) -> bool` — handles `Key::Tab` → `ta.insert_tab()`, Ctrl+n / Down → CursorMove::Down, Ctrl+p / Up → CursorMove::Up, for every input type)
  - src/components/textinput.rs:675-711 (event: exit_popup, newline (Multiline only), else `Self::process_inputs(ta, &input)`; returns Consumed only when `modified`)
  - src/components/textinput.rs:205-206 (`let count = self.get_text().len();` in draw_char_count)
  - vim_style_key_config.ron:29 (`status_reset_item: Some(( code: Char('U'), modifiers: "SHIFT")),`); src/keys/key_list.rs:207 (default `undo_commit` is Shift+U); the default status_reset_item is Shift+D (key_list.rs:172), which doesn't collide in the Status tab
  - src/keys/key_list.rs:257-264 (test_apply_vim_style_example parses the ron file)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Multiline inputs keep every current key.

[PRE_GATE]
true

[MUTATION_SPEC]
1. textinput.rs: add
	/// keys that only make sense in a multi-line editor
	fn is_multiline_only(input: &Input) -> bool {
		matches!(
			input,
			Input { key: Key::Tab, ctrl: false, alt: false, .. }
				| Input { key: Key::Char('n' | 'p'), ctrl: true, alt: false, .. }
				| Input { key: Key::Up | Key::Down, ctrl: false, alt: false, .. }
		)
	}
   and in event, before `Self::process_inputs(ta, &input)`: `} else if self.input_type != InputType::Multiline && Self::is_multiline_only(&input) { false } else { Self::process_inputs(ta, &input) }` so these keys return NotConsumed for single-line and password inputs.
2. textinput.rs draw_char_count: `self.get_text().len()` → `self.get_text().chars().count()`.
3. vim_style_key_config.ron: delete the `status_reset_item: Some(( code: Char('U'), modifiers: "SHIFT")),` line (falls back to the default Shift+D).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE '\bfn is_multiline_only\(' src/components/textinput.rs && grep -qF 'get_text().chars().count()' src/components/textinput.rs && ! grep -qF 'status_reset_item' vim_style_key_config.ron

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7F: Revision Files Don't Stay at "Loading ..."

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7F: If listing a commit's files fails, show the error and an empty list instead of "Loading ..." forever.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/revision_files.rs
READ_ONLY_REFS:
  - src/components/revision_files.rs:125-150 (`fn refresh_files`: `if let Ok(last) = result.result { ... self.files = Some(last); }` — on Err nothing is set, so `self.files` stays None)
  - src/components/revision_files.rs:330-345 (draw: `if self.files.is_some() { list } else { loading_text }`)
  - the component holds `queue: Queue` (revision_files.rs:47); `FileTree` derives Default (filetreelist/src/filetree.rs:33)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
1. refresh_files: turn the `if let Ok(last) = result.result` into a match; on `Err(e)`: `log::error!("tree files error: {e}")`, push `InternalEvent::ShowErrorMsg(format!("listing files failed:\n{e}"))`, set `self.tree = FileTree::default()` and `self.files = Some(Vec::new())`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'tree files error' src/components/revision_files.rs && grep -qF 'self.files = Some(Vec::new())' src/components/revision_files.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7G: Status Tree Keeps Its Selection; Commit List Clamps

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7G: After a status refresh the file tree re-finds the previously selected file by exact path (the binary search assumed sorted paths, which tree order isn't, so the selection jumped); the commit list clamps its selection when the list shrinks.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/utils/statustree.rs
  - src/components/commitlist.rs
READ_ONLY_REFS:
  - src/components/utils/statustree.rs:192-208 (`fn find_last_selection`: `self.tree.items().binary_search_by(|e| e.info.full_path.as_str().cmp(last_selection))`; tree order interleaves folders and files, e.g. `a-b` sorts before `a/`, so the search misses)
  - src/components/commitlist.rs:208-215 (`pub fn set_commits(&mut self, commits: IndexSet<CommitId>)`: replaces commits without touching `self.selection`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
1. statustree.rs find_last_selection: first look for an exact match with `self.tree.items().iter().position(|e| e.info.full_path == last_selection)`; if none, fall back to the index of the first item whose path sorts after `last_selection`, else the last item. Remove the `binary_search_by`.
2. commitlist.rs set_commits: after replacing commits, `self.selection = self.selection.min(self.commits.len().saturating_sub(1));`.
3. Test, in statustree.rs tests: `test_keep_selection_with_dash_and_slash` — items `["a-b", "a/c"]` (tree order puts the `a/` folder and `a/c` relative to `a-b` differently than string order), select `a/c`, call `update` with the same items again, assert the selected item's path is still `a/c`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! grep -qF 'binary_search_by' src/components/utils/statustree.rs && grep -qF 'self.selection.min(self.commits.len().saturating_sub(1))' src/components/commitlist.rs && grep -qE '\bfn test_keep_selection_with_dash_and_slash\b' src/components/utils/statustree.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7H: Remote Tag and Remote URL Errors Are Shown

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7H: The tag list reports a failed remote-tags lookup, and "update remote URL" tells the user when the URL can't be read instead of doing nothing.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/taglist.rs
  - src/popups/remotelist.rs
READ_ONLY_REFS:
  - src/popups/taglist.rs:344-353 (`if let Some(Ok(missing_remote_tags)) = job.result() { ... }` — an Err is dropped)
  - src/popups/remotelist.rs:461-472 (`fn update_remote_url(&self)`: `if let Ok(Some(url)) = remote_url { push UpdateRemoteUrl }` — Ok(None) and Err do nothing)
  - both popups hold `queue: Queue`; InternalEvent::ShowErrorMsg(String)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES.

[PRE_GATE]
true

[MUTATION_SPEC]
1. taglist.rs: match `job.result()`: `Some(Ok(tags))` as now; `Some(Err(e))` → `self.queue.push(InternalEvent::ShowErrorMsg(format!("checking remote tags failed:\n{e}")))`.
2. remotelist.rs update_remote_url: `Ok(None)` → ShowErrorMsg(format!("remote '{remote_name}' has no URL")); `Err(e)` → ShowErrorMsg(format!("reading remote URL failed:\n{e}")).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF 'checking remote tags failed' src/popups/taglist.rs && grep -qF 'has no URL' src/popups/remotelist.rs && grep -qF 'reading remote URL failed' src/popups/remotelist.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7I: Fuzzy Finder: Enter Picks, Esc Cancels

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7I: The fuzzy finder applies a match only on Enter; Esc closes it without changing the branch list or file tree selection.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/fuzzy_find.rs
READ_ONLY_REFS:
  - src/popups/fuzzy_find.rs:108-127 (`fn refresh_selection`: pushes `InternalEvent::FuzzyFinderChanged(idx, self.contents[idx].clone(), target)` whenever the highlighted match changes — live preview, so Esc can't undo it)
  - src/popups/fuzzy_find.rs event (after STEP 6C): exit_popup or enter → `self.hide(); return Ok(EventState::Consumed);`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Don't change FuzzyFinderChanged's shape or the app.rs handler.

[PRE_GATE]
grep -qF 'self.find_text.hide();' src/popups/fuzzy_find.rs

[MUTATION_SPEC]
1. refresh_selection: keep updating `self.selected_index`, but stop pushing FuzzyFinderChanged there.
2. Add `fn commit_selection(&self)` that pushes FuzzyFinderChanged for `self.selected_index` (when both it and `self.target` are Some) — the code moved out of refresh_selection.
3. event: split the exit/enter branch — enter → `self.commit_selection(); self.hide();`; exit_popup → `self.hide();` only. Both return Consumed.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE '\bfn commit_selection\(&self\)' src/popups/fuzzy_find.rs && test "$(grep -cF 'InternalEvent::FuzzyFinderChanged(' src/popups/fuzzy_find.rs)" = 1 && grep -qF 'self.commit_selection();' src/popups/fuzzy_find.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7J: Status Tab and Diff Behave Correctly

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7J: the diff selection, focus and fetch/pull/push availability are correct in the Status tab.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/*
  - src/tabs/status.rs
  - src/strings.rs
READ_ONLY_REFS:
  - neb: BUG-0052, BUG-0062 (part), BUG-0056 (part), TASK-0082. Replaces 7B + 7C
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Pull availability keeps its current rule.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step: each item is a required behavior. The implementation is the coder's choice (repo-rules, Outcome steps).
1. Extending the diff selection down stops at the last line.
   Proof: test `t7j_selection_stops_at_last_line`.
2. Discarding lines with no added or deleted line selected opens no prompt.
   Proof: test `t7j_empty_discard_no_prompt`.
3. If the focused diff has finished loading and has no content, focus returns to the file list it came from. A diff that is still loading keeps focus.
   Proof: test `t7j_focus_leaves_only_loaded_empty_diff`.
4. Fetch needs only a fetch remote, not an upstream. Pull still needs both.
   Proof: test `t7j_fetch_without_upstream`.
5. Push is not offered on a detached HEAD.
   Proof: test `t7j_no_push_when_detached`.
6. Remote availability is refreshed whenever the visible Status tab updates.
   Proof: validator reads the code path.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t7j_ 2>&1 | grep -cE 't7j_.* ok$')" -ge 5

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7K: Keys and Hints Do What They Say

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7K: keys reach the right handler and their hints are accurate.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/textinput.rs
  - src/popups/*
  - src/tabs/revlog.rs
  - src/strings.rs
  - vim_style_key_config.ron
READ_ONLY_REFS:
  - neb: BUG-0053, BUG-0063, BUG-0056 (part). Replaces 7E + 7I + the key and hint parts of 7D
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Multiline inputs keep every current key. The FuzzyFinderChanged event keeps its shape.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step: each item is a required behavior. The implementation is the coder's choice (repo-rules, Outcome steps).
1. Single-line and password inputs don't consume Tab, Up, Down, Ctrl+n or Ctrl+p.
   Proof: test `t7k_single_line_passes_keys_through`.
2. The input character counter counts characters, not bytes.
   Proof: test `t7k_counter_counts_chars`.
3. The vim example keymap has no status_reset_item / undo_commit collision.
   Proof: test `t7k_vim_keymap_no_collision`.
4. The fuzzy finder applies a match only on Enter. Esc and moving the highlight apply nothing.
   Proof: test `t7k_fuzzy_applies_only_on_enter`.
5. The Quit hint includes the real quit key as well as the exit key.
   Proof: test `t7k_quit_hint_shows_quit_key`.
6. The diff jump hint lists only Home and End.
   Proof: test `t7k_jump_hint_home_end_only`.
7. In the log, Esc closes commit details when no search is active. An active search is still cancelled first.
   Proof: validator reads the code path.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t7k_ 2>&1 | grep -cE 't7k_.* ok$')" -ge 6

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7L: Failures and Confirmations Tell the Truth

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7L: failed lookups are shown and the force-push prompt names the real branch.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/revision_files.rs
  - src/popups/*
  - src/strings.rs
READ_ONLY_REFS:
  - neb: BUG-0055, BUG-0062 (rest), BUG-0056 (part). Replaces 7F + 7H + the force-push part of 7D
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Successful lookups behave as before.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step: each item is a required behavior. The implementation is the coder's choice (repo-rules, Outcome steps).
1. The force-push prompt shows the full branch name (feat/login, not login), without a refs/heads/ prefix.
   Proof: test `t7l_force_push_full_branch`.
2. If listing a commit's files fails, an error is shown and Loading ends with an empty list, without retrying in a loop.
   Proof: validator reads the code path.
3. A failed remote-tag lookup shows an error.
   Proof: validator reads the code path.
4. Updating a remote URL shows an error when the URL is missing or unreadable.
   Proof: validator reads the code path.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t7l_ 2>&1 | grep -cE 't7l_.* ok$')" -ge 1

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7M: Selections Survive a Refresh

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 7M: lists keep a valid, expected selection after refresh.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/utils/*
  - src/components/commitlist.rs
READ_ONLY_REFS:
  - neb: BUG-0054 (part). Replaces 7G
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. When the selected path is gone, selection still moves to its nearest neighbor as the existing tests expect.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step: each item is a required behavior. The implementation is the coder's choice (repo-rules, Outcome steps).
1. With files a-b and a/c and a-b selected, refreshing the same list keeps a-b selected.
   Proof: test `t7m_refresh_keeps_dash_path`.
2. Shrinking the commit list clamps the selection to the last commit. An empty list is safe.
   Proof: test `t7m_commit_selection_clamps`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t7m_ 2>&1 | grep -cE 't7m_.* ok$')" -ge 2

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 7N: Phase 7 Review Fixes

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 7N: the log selection survives a history reload, a loaded empty diff releases focus, and a failed remote-tag lookup doesn't interrupt the tag list.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/*
  - src/tabs/*
  - src/popups/taglist.rs
  - src/strings.rs
READ_ONLY_REFS:
  - neb: BUG-0064, BUG-0065, BUG-0066
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The log revert confirmation (TASK-0087) is not part of this step.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

1. When history reloads, the Log tab keeps the same commit selected, by ID.
   Edge cases:
   a. The newest commit was selected: select the new newest commit.
      Proof: guard test `t7n_reload_newest_stays_newest`.
   b. An older commit was selected, and commits were added above it or it arrives in a later batch: select that commit.
      Proof: test `t7n_reload_follows_commit`.
   c. The selected commit is gone (amend, reword, reset): when loading ends, select the old position, clamped to the list. An empty history is safe.
      Proof: test `t7n_reload_missing_commit_clamps`.
   d. Until the selection is restored, no action may receive a different commit: there is no selected commit.
      Proof: test `t7n_reload_no_wrong_commit_while_loading`.
   e. The user moves the selection, or a jump-to-commit runs, during loading: that choice wins over the restore.
      Proof: guard test `t7n_reload_user_choice_wins`.
2. Focus leaves the Status diff whenever it has finished loading with zero lines.
   Edge cases:
   a. Loaded with zero lines (empty file, mode-only change), or no file selected: focus returns to its file list.
      Proof: test `t7n_zero_line_diff_returns_focus`.
   b. Still loading, including a reload after a diff option change: focus stays.
      Proof: existing `t7j_focus_leaves_only_loaded_empty_diff`, plus the validator's trace.
3. A failed background remote-tag lookup never opens a popup.
   Edge cases:
   a. Offline, no credentials, or several remotes without origin: log the error and show in the tag list that remote status is unknown.
      Proof: test `t7n_remote_tags_failure_is_inline`.
   b. Failure after an earlier success: the old missing-on-remote markers are cleared. A later success clears the unknown notice.
      Proof: test `t7n_remote_tags_state_resets`.
   c. No remotes: no lookup and no notice.
      Proof: validator's trace.

Must still work:
- The stash list clamps its selection when it shrinks (set_commits).
- Marked commits, search highlighting and jump-to-commit in the Log tab.
- Staging one of several hunks keeps focus in the diff.
- Pushing and deleting tags still report their own errors.
- The app snapshot tests, unchanged.

Allowed test change: in `t7m_commit_selection_clamps`, only the final clear() block may be removed (it asserts the BUG-0064 regression).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t7n_ 2>&1 | grep -cE 't7n_.* ok$')" -ge 8

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 8: Data loss, confirmations, input, hints, layout

Outcome steps (repo-rules, "Outcome steps"), planned with the TASK-0091 trial rule: each step lists the writers of the state it changes, and its edge cases say what wins. The decisions D1-D12 in the Phase 8 header note are settled product calls. A case they don't cover that needs a product decision is `Blocked`, not a guess.

### STEP 8A: Abort Keeps What the Merge Didn't Touch

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8A: aborting a merge or revert keeps untracked files and unrelated unstaged edits, as git does.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/merge.rs
  - asyncgit/src/sync/reset.rs
  - src/strings.rs
READ_ONLY_REFS:
  - neb: BUG-0070. Decision D1
  - git-reset(1) --merge, git-merge(1) --abort
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Discarding a file from the Status tab (reset_workdir on a path) and aborting a rebase don't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the worktree, index and pending state: the merge or revert, the user's edits and staging since it started, conflict resolution, and the abort.

1. A confirmed abort of a merge or revert resets only what is staged or conflicted, then clears the pending state.
   Edge cases:
   a. An untracked file or directory, anywhere in the repo: it survives, unchanged.
      Proof: test `t8a_abort_keeps_untracked`.
   b. An ignored file: it survives.
      Proof: guard test `t8a_abort_keeps_ignored`.
   c. An unstaged edit or deletion in a file whose index entry equals HEAD: the user's change wins and survives.
      Proof: test `t8a_abort_keeps_unstaged`.
   d. A file the merge or revert added that is still staged: it is removed. One the user has since unstaged is untracked, so case a wins.
      Proof: guard test `t8a_abort_removes_added`.
   e. A conflicted path, edited or not, including modify/delete: it returns to HEAD, or is removed when HEAD has no such path. The abort wins over the resolution.
      Proof: guard test `t8a_abort_resets_conflicts`.
   f. A staged change with no unstaged edit on top, whoever staged it: it returns to HEAD.
      Proof: guard test `t8a_abort_resets_staged`.
   g. A non-conflicted file with a staged change and a different unstaged edit on top: refuse before anything changes. The error names every such file, and the pending state stays.
      Proof: test `t8a_abort_refuses_mixed_edit`.
   h. Paths containing `*`, `?` or `[`: they are literal paths and never match another file.
      Proof: test `t8a_abort_paths_are_literal`.
   i. HEAD can't be read: return the error and change nothing.
      Proof: validator's trace.
   j. A merge and a revert both follow a-i.
      Proof: test `t8a_abort_revert_keeps_untracked`.
2. The abort-merge and abort-revert prompt says that staged changes and conflict resolutions are lost, and that untracked files and other unstaged edits are kept.
   Proof: test `t8a_abort_prompt_is_accurate`.

Must still work:
- The existing reset_workdir tests, unchanged.
- The abort-rebase prompt and behavior.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8a_ 2>&1 | grep -cE 't8a_.* ok$')" -ge 10

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8B: A Failed Switch Discards Nothing

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8B: "discard all local changes" loses nothing unless the branch switch can succeed.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/branch/mod.rs
  - asyncgit/src/sync/status.rs
  - asyncgit/src/sync/mod.rs
  - src/popups/checkout_option.rs
READ_ONLY_REFS:
  - neb: BUG-0071. Decision D3
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The "keep local changes" option doesn't change. The confirmation for this option is STEP 8E.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of HEAD, the index, the worktree and local branches: the discard, the checkout, creating a tracking branch, and other processes.

1. "Discard all local changes" checks everything that can refuse the switch before it discards or creates anything.
   Edge cases:
   a. The switch can succeed: staged and unstaged tracked changes are discarded and HEAD is on the target.
      Proof: guard test `t8b_discard_switch_succeeds`.
   b. An untracked file is in the target's way: refuse and name it. HEAD, index, worktree and branches are unchanged.
      Proof: test `t8b_untracked_collision_changes_nothing`.
   c. Untracked files that aren't in the way: they survive, and they don't block a switch to a local or a remote branch.
      Proof: test `t8b_untracked_bystander_survives`.
   d. An ignored file is in the way: the target wins, as in git.
      Proof: validator's trace.
   e. The target is a remote branch whose local name already exists: refuse and change nothing.
      Proof: test `t8b_existing_local_name_changes_nothing`.
   f. The target is gone: refuse and change nothing.
      Proof: test `t8b_missing_target_changes_nothing`.
   g. HEAD is unborn or unreadable: refuse and change nothing. A detached HEAD switches normally.
      Proof: validator's trace.
   h. Writing fails after the checks passed: show the error, leave HEAD where it was and leave no new branch behind.
      Proof: validator's trace.

Must still work:
- test_discard_status and test_checkout_remote_branch, unchanged.
- A failed switch leaves the picker open under the error.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8b_ 2>&1 | grep -cE 't8b_.* ok$')" -ge 5

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8C: Confirm Revert and Detached Checkout

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8C: revert and log checkout ask first, and refuse if the repo changed while asking.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/gitui.rs
  - src/queue.rs
  - src/strings.rs
  - src/popups/confirm.rs
  - src/components/commitlist.rs
  - src/tabs/revlog.rs
  - src/tabs/stashlist.rs
  - asyncgit/src/sync/utils.rs
  - asyncgit/src/sync/mod.rs
READ_ONLY_REFS:
  - neb: BUG-0042 (part), TASK-0087. Decisions D2, D4
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Log selection, restore and search precedence don't change (BUG-0067 and BUG-0069 are parked). Other actions get confirmations in 8D-8F.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the pending confirmation: open, Enter, Esc. Writers of what it depends on: list refresh, selection moves, and other processes changing HEAD, refs or repo state.

1. Revert and checkout in the Log run only after a confirmation that names the action, the commit (short id and subject) and the current branch. Checkout also says that HEAD will be detached.
   Edge cases:
   a. The key is pressed: nothing in the repo changes yet.
      Proof: tests `t8c_revert_asks_first` and `t8c_checkout_asks_first`.
   b. Esc: nothing runs, then or later.
      Proof: test `t8c_cancel_runs_nothing`.
   c. Enter: the action runs once. Revert switches to Status only on success. An error is shown.
      Proof: test `t8c_confirm_runs_once`.
   d. The list refreshes or its selection moves while the prompt is open: the commit named in the prompt wins.
      Proof: test `t8c_prompt_pins_commit`.
   e. No commit is selected (empty list, or a restore is pending): no prompt.
      Proof: guard test `t8c_no_selection_no_prompt`.
   f. HEAD is detached: the prompt names its short id as the current position.
      Proof: validator's trace.
2. A repo change while the prompt is open wins over Enter: nothing runs and an error says the repo changed. Build this check so later confirmations can reuse it.
   Edge cases:
   a. HEAD's commit changed.
      Proof: test `t8c_stale_confirm_refuses`.
   b. HEAD points at another branch with the same commit, or became detached or attached.
      Proof: test `t8c_stale_branch_refuses`.
   c. The repo state changed (a merge, revert or rebase started or ended).
      Proof: test `t8c_stale_state_refuses`.
   d. HEAD or the state can't be read at either moment: refuse with that error.
      Proof: validator's trace.
   e. Only worktree files changed: not stale. The action's own clean-tree checks still apply.
      Proof: validator's trace.
3. Both keys and hints are disabled unless the repo state is clean.
   Edge cases:
   a. Merge, revert, rebase, or any other pending state: no prompt and no action.
      Proof: test `t8c_pending_state_blocks`.
   b. A clean state with a dirty worktree: the prompt opens.
      Proof: validator's trace.
4. The Stashes tab has no commit checkout: no action, prompt or hint, with or without marks.
   Proof: test `t8c_stashlist_has_no_checkout`.
5. A confirmation's whole message is readable at 80x24. A name too long to fit is shortened in the middle, and the action and commit id always stay visible.
   Proof: test `t8c_confirm_fits_80x24`.

Must still work:
- Every existing confirmation.
- Revert and other commit actions stay off while a search is running, as today.
- The t7m and t7n tests, and the app snapshots.

Allowed test change: the `popup_with` helper in confirm.rs and `impl Default for CommitList` in the tests may set new fields. No assertion changes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8c_ 2>&1 | grep -cE 't8c_.* ok$')" -ge 12

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8D: Confirm Merge, Rebase and Submodule Update

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8D: merge, rebase and submodule update ask first, and refuse if their target changed.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/queue.rs
  - src/strings.rs
  - src/popups/confirm.rs
  - src/popups/branchlist.rs
  - src/popups/submodules.rs
  - asyncgit/src/sync/submodules.rs
  - asyncgit/src/sync/mod.rs
READ_ONLY_REFS:
  - neb: BUG-0042 (part). Decisions D2, D4. Reuses the stale check from 8C
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. How merge, rebase and update work once confirmed doesn't change.

[PRE_GATE]
grep -rqF 'fn t8c_stale_confirm_refuses' src

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the target: branch-list refresh and selection, submodule-list refresh and selection, and other processes changing refs, HEAD or submodules.

1. Merge and rebase run only after a confirmation naming the operation, the selected branch (local or remote, with short id) and the current branch.
   Edge cases:
   a. The key is pressed, or Esc follows: nothing changes and the branch list stays open.
      Proof: tests `t8d_merge_asks_first` and `t8d_rebase_asks_first`.
   b. The list refreshes or reorders while the prompt is open: the branch named in the prompt wins.
      Proof: test `t8d_prompt_pins_branch`.
   c. That branch moved or was deleted, or HEAD or the repo state changed: refuse with the repo-changed error.
      Proof: test `t8d_moved_branch_refuses`.
   d. A local and a remote branch share a name: the one named in the prompt is used.
      Proof: validator's trace.
   e. The current branch, or an empty list: no prompt.
      Proof: guard test `t8d_invalid_branch_no_prompt`.
   f. Merge, revert, rebase or another pending state: key and hint are disabled.
      Proof: test `t8d_pending_state_blocks`.
   g. HEAD is unborn: show the error without a prompt.
      Proof: validator's trace.
   h. Success closes the list and switches tabs as today. Failure leaves the list open under the error.
      Proof: validator's trace.
2. Submodule update runs only after a confirmation naming the submodule and the commit it will check out.
   Edge cases:
   a. The key is pressed, or Esc follows: nothing changes.
      Proof: test `t8d_submodule_asks_first`.
   b. The list refreshes while the prompt is open: the submodule named in the prompt wins.
      Proof: validator's trace.
   c. Its recorded commit or checked-out commit changed, or it was removed: refuse with the repo-changed error.
      Proof: test `t8d_moved_submodule_refuses`.
   d. It isn't initialized: the prompt says it will be initialized, and a confirmed update does so.
      Proof: validator's trace.
   e. No submodule is selected: no prompt.
      Proof: validator's trace.
   f. The parent repo has a pending state: update is still offered (D4 doesn't cover it).
      Proof: validator's trace.

Must still work:
- Branch checkout, delete, rename, reset and compare.
- Opening a submodule and its parent.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8d_ 2>&1 | grep -cE 't8d_.* ok$')" -ge 8

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8E: Confirm Hard Reset, Discard and Undo

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8E: hard reset and discard-all ask twice, and undo can't run on a changed or busy repo.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/queue.rs
  - src/strings.rs
  - src/popups/confirm.rs
  - src/popups/reset.rs
  - src/popups/checkout_option.rs
  - src/tabs/status.rs
  - asyncgit/src/sync/utils.rs
  - asyncgit/src/sync/mod.rs
READ_ONLY_REFS:
  - neb: BUG-0042 (part), BUG-0074 (part). Decisions D2, D3, D4. Reuses 8B and the stale check from 8C
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Soft and Mixed reset and "keep local changes" need no second confirmation.

[PRE_GATE]
grep -rqF 'fn t8b_untracked_collision_changes_nothing' src asyncgit/src && grep -rqF 'fn t8c_stale_confirm_refuses' src

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the pick: picker open (safe option), Up, Down. Writers of the target: picker open, and other processes changing refs, HEAD or repo state.

1. Enter on Hard reset or "discard all local changes" opens a confirmation naming the target and saying uncommitted changes will be lost.
   Edge cases:
   a. Enter in the picker: nothing changes yet.
      Proof: tests `t8e_hard_reset_asks_first` and `t8e_discard_asks_first`.
   b. Esc on the confirmation: back to the picker with the same pick, and nothing runs.
      Proof: test `t8e_cancel_returns_to_picker`.
   c. HEAD, the repo state or the target branch changed since the confirmation opened: refuse, and leave the picker open. The next Enter confirms against the target as it is then.
      Proof: test `t8e_stale_pick_refuses`.
   d. Confirmed and successful: both popups close and the app refreshes.
      Proof: validator's trace.
   e. A confirmed discard fails: the picker stays open under the error, and 8B's guarantees hold.
      Proof: validator's trace.
2. Both pickers stop at their first and last option.
   Proof: test `t8e_pickers_do_not_wrap`.
3. A successful reset of any kind refreshes the app.
   Proof: test `t8e_reset_requests_refresh`.
4. Undo names the commit it undoes (short id and subject) and says the changes stay staged.
   Edge cases:
   a. Merge, revert, rebase or another pending state: key and hint are disabled.
      Proof: test `t8e_undo_blocked_when_pending`.
   b. HEAD or the state changed since the prompt opened: refuse with the repo-changed error.
      Proof: test `t8e_stale_undo_refuses`.
   c. HEAD has no parent or is unborn: show an error without a prompt.
      Proof: test `t8e_undo_without_parent`.
   d. Before Enter, nothing is changed and no refresh is requested.
      Proof: validator's trace.

Must still work:
- Both pickers open on the safe option every time.
- Aborting and continuing a rebase.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8e_ 2>&1 | grep -cE 't8e_.* ok$')" -ge 9

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8F: Pushes and Prompts Name Their Targets

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8F: push tags asks first, force-push works when behind, and prompts name what they act on.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/queue.rs
  - src/strings.rs
  - src/popups/confirm.rs
  - src/popups/push.rs
  - src/popups/push_tags.rs
  - src/popups/taglist.rs
  - src/tabs/revlog.rs
  - src/tabs/status.rs
  - src/tabs/stashlist.rs
  - src/components/diff.rs
READ_ONLY_REFS:
  - neb: BUG-0042 (part), BUG-0074 (rest). Decisions D2, D5
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Normal push availability doesn't change. The pre-push hook's tag ref is BUG-0073 (parked).

[PRE_GATE]
grep -rqF 'fn t8c_stale_confirm_refuses' src

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the push remote: git config, adding/renaming/deleting remotes, and the push popup's explicit-remote override. Writers of force-push availability: branch lookup, upstream compare, remote lookup.

1. Push tags, from the Log and from the tag list, asks first and names the remote.
   Edge cases:
   a. The key is pressed, or Esc follows: nothing is pushed.
      Proof: test `t8f_push_tags_asks_first`.
   b. No remote can be chosen (none, or several without a default): an error and no prompt.
      Proof: test `t8f_push_tags_without_remote`.
   c. Confirmed: hooks, credentials and progress work as today.
      Proof: validator's trace.
2. For push tags, force-push and remote-tag delete, the remote named in the prompt is the remote pushed to.
   Edge cases:
   a. The branch upstream, pushDefault and the default remote differ: the prompt names the one that operation will use.
      Proof: test `t8f_prompt_names_push_remote`.
   b. That choice changed while the prompt was open, or the remote is gone: refuse with the repo-changed error.
      Proof: test `t8f_changed_remote_refuses`.
   c. An earlier push left an explicit-remote override: it never leaks into a later push.
      Proof: validator's trace.
3. Force-push is offered, by key and hint, according to the branch state.
   Edge cases:
   a. Only behind upstream: offered, still behind its confirmation.
      Proof: test `t8f_force_push_when_behind`.
   b. Ahead, or diverged: offered.
      Proof: guard test `t8f_force_push_when_ahead`.
   c. Equal to upstream: not offered.
      Proof: guard test `t8f_no_force_push_when_equal`.
   d. No upstream, or the compare failed: offered as today.
      Proof: validator's trace.
   e. Branch name not loaded, detached HEAD, or no push remote: not offered.
      Proof: validator's trace.
   f. Normal push while only behind: still not offered.
      Proof: guard test `t8f_no_normal_push_when_behind`.
4. These prompts name their target.
   Edge cases:
   a. Stash pop: short id and message.
      Proof: test `t8f_stash_pop_names_stash`.
   b. Remote-tag delete: tag and remote.
      Proof: test `t8f_tag_delete_names_tag`.
   c. Hunk and line discard: the file path, plus the line count for lines.
      Proof: test `t8f_discard_names_path`.
   d. Force-push: the full branch name and the remote.
      Proof: test `t8f_force_push_names_remote`.

Must still work:
- Deleting a local tag in a repo without remotes.
- Deleting a remote branch on its own remote.
- t7j_no_push_when_detached.

Allowed test change: `t7l_force_push_full_branch` and `popup_with` may add the remote to the setup and to the expected message. The full-branch assertions stay. The ResetLines match in diff.rs's tests may add fields, with the same assertions.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8f_ 2>&1 | grep -cE 't8f_.* ok$')" -ge 12

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8G: Branch and Tag Input Is Validated

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8G: branch and tag popups block bad input and keep it when git fails.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/create_branch.rs
  - src/popups/rename_branch.rs
  - src/popups/tag_commit.rs
  - src/components/textinput.rs
  - src/strings.rs
  - asyncgit/src/sync/tags.rs
  - asyncgit/src/sync/mod.rs
READ_ONLY_REFS:
  - neb: BUG-0057 (part), BUG-0046 (part). Decisions D6, D7, D9
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Branch-name character normalization and the tag.gpgsign refusal don't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the text, mode and target: open, typing, entering annotation mode, Esc, success, failure.

1. Submit works, and its hint is enabled, only for valid input. Invalid input stays visible with the inline warning.
   Edge cases:
   a. Branch create or rename, with an empty or invalid name, or a name the validator errors on: blocked.
      Proof: test `t8g_invalid_branch_blocked`.
   b. Tag name that is empty, whitespace, has spaces or NUL, or is an invalid ref: blocked, for submit and for annotate, without a panic.
      Proof: test `t8g_invalid_tag_blocked`.
   c. Annotation that is empty or only whitespace: blocked.
      Proof: test `t8g_empty_annotation_blocked`.
   d. Annotate with a tag name that already exists: blocked before the mode changes.
      Proof: test `t8g_existing_tag_not_annotated`.
   e. Rename to the unchanged name: close, with no git call and no error.
      Proof: test `t8g_unchanged_rename_closes`.
2. A failed submit wins over clearing: the popup, text, mode, tag name and target all stay, with the error on top.
   Edge cases:
   a. Branch create fails.
      Proof: test `t8g_create_failure_keeps_input`.
   b. Branch rename fails.
      Proof: test `t8g_rename_failure_keeps_input`.
   c. Tagging fails in either mode, including the gpgsign refusal.
      Proof: test `t8g_tag_failure_keeps_input`.
3. Every open starts clean, whatever the last one left.
   Edge cases:
   a. After Esc, create branch and tag are empty, and tag is in name mode.
      Proof: test `t8g_reopen_is_clean`.
   b. Rename shows the current name of the branch it was opened for.
      Proof: guard test `t8g_rename_opens_with_name`.
4. The annotate key in annotation mode never replaces the tag name.
   Proof: test `t8g_annotate_twice_keeps_name`.

Must still work:
- A successful rename returns to the branch list.
- Multiline annotations.
- The t7k text input tests.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8g_ 2>&1 | grep -cE 't8g_.* ok$')" -ge 11

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8H: Remote Input Is Validated

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8H: remote popups block bad input and keep it when git fails.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/create_remote.rs
  - src/popups/rename_remote.rs
  - src/popups/update_remote_url.rs
  - src/strings.rs
  - asyncgit/src/sync/remotes/mod.rs
READ_ONLY_REFS:
  - neb: BUG-0057 (part), BUG-0046 (part). Decisions D6, D7
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. URLs aren't rewritten or checked for a scheme: local paths are valid.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the text, stage and target remote: open, typing, moving from name to URL, Esc, success, failure.

1. Submit works, and its hint is enabled, only for valid input.
   Edge cases:
   a. A name that is empty, invalid or contains NUL: blocked without a panic, with a remote-name warning (not the branch one).
      Proof: test `t8h_invalid_name_blocked`.
   b. A new remote's name already exists: blocked at the name stage.
      Proof: test `t8h_existing_name_blocked`.
   c. A URL that is empty or only whitespace: blocked, in create and in update.
      Proof: test `t8h_empty_url_blocked`.
   d. A local path, including one with spaces: accepted.
      Proof: guard test `t8h_path_url_accepted`.
   e. An unchanged name or URL: close, with no git call.
      Proof: test `t8h_unchanged_closes`.
2. A failed submit wins over clearing: the popup, text, stage and target stay, with the error on top.
   Edge cases:
   a. Create fails: the URL stage, name and URL stay.
      Proof: test `t8h_create_failure_keeps_input`.
   b. Rename fails.
      Proof: test `t8h_rename_failure_keeps_input`.
   c. URL update fails.
      Proof: test `t8h_url_failure_keeps_input`.
3. Every open starts clean: create at an empty name stage, rename and update with the current value of the remote they were opened for.
   Proof: guard test `t8h_reopen_is_clean`.
4. The create popup's confirm hint says name at the name stage and URL at the URL stage.
   Proof: test `t8h_confirm_hint_follows_stage`.

Must still work:
- A successful change refreshes the remote list.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8h_ 2>&1 | grep -cE 't8h_.* ok$')" -ge 10

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8I: Stash Message, Go to Line and Submodule Status

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8I: stash and go-to-line input is never stale, and statuses are readable.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/popups/stashmsg.rs
  - src/popups/goto_line.rs
  - src/popups/submodules.rs
  - src/strings.rs
READ_ONLY_REFS:
  - neb: BUG-0057 (part). Decisions D6, D7, D8
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. What gets stashed for each option doesn't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the stash message and options: open, typing, Esc, success, failure. Writers of the line input and its validity: open (new maximum), typing, Backspace, Esc, Enter.

1. The stash message popup handles each input state.
   Edge cases:
   a. Empty or only whitespace: stash with no message.
      Proof: test `t8i_blank_stash_message`.
   b. Failure: the popup, text and options stay. The error has no Rust debug output.
      Proof: test `t8i_stash_failure_keeps_input`.
   c. Reopen after Esc: empty, with the options it was just opened with.
      Proof: test `t8i_stash_reopen_is_clean`.
2. Go to line judges only the current text against the current maximum.
   Edge cases:
   a. Empty, including after deleting invalid text: not invalid. Enter closes without jumping.
      Proof: test `t8i_goto_empty_is_valid`.
   b. Out of range, or a lone or misplaced `-`: shown in red. Enter keeps the popup and text and opens no error popup.
      Proof: test `t8i_goto_invalid_stays_open`.
   c. In range, positive or negative: jump and close. `-0` is line 0.
      Proof: test `t8i_goto_negative_zero`.
   d. Every open: empty and not invalid.
      Proof: guard test `t8i_goto_reopen_is_clean`.
3. Submodule status shows plain words instead of debug flags.
   Edge cases:
   a. Every combination of flags gets words, including no flags (status unknown).
      Proof: test `t8i_submodule_status_words`.

Must still work:
- A successful stash switches to the Stashes tab.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8i_ 2>&1 | grep -cE 't8i_.* ok$')" -ge 8

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8J: Commit Popup Follows git

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8J: commit messages, hook rejection and no-verify behave as in git.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/popups/commit.rs
  - src/strings.rs
READ_ONLY_REFS:
  - neb: BUG-0057 (rest). Decision D10
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The commit draft survives Esc. post-commit hook failures are still reported after a successful commit.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of the draft and mode: open (template, reword, merge, revert), prepare-commit-msg, typing, amend, history, signoff, editor, success. Writers of no-verify: its key, open, success, Esc, failed attempts, editor round trip.

1. Commit is enabled and runs only for a message with content.
   Edge cases:
   a. Empty or only whitespace: blocked in every mode.
      Proof: test `t8j_whitespace_blocked`.
   b. Only comment lines, using core.commentChar: blocked.
      Proof: test `t8j_comments_only_blocked`.
   c. The unchanged template: blocked as today.
      Proof: guard test `t8j_template_blocked`.
   d. Content plus comments: allowed.
      Proof: guard test `t8j_content_allowed`.
   e. commit-msg empties the message: no commit, an error, and the draft stays.
      Proof: validator's trace.
2. A failing prepare-commit-msg wins over open.
   Edge cases:
   a. It rejects, or can't run: the popup doesn't open, the error is shown, and the draft and mode are what they were before this open.
      Proof: test `t8j_prepare_rejection_blocks_open`.
   b. It succeeds: its edited message is used. No hook: the popup opens as today.
      Proof: guard test `t8j_prepare_success_opens`.
   c. No-verify never skips this hook.
      Proof: validator's trace.
3. No-verify lasts until the commit succeeds or the popup is closed.
   Edge cases:
   a. A failed or aborted attempt: it stays on.
      Proof: test `t8j_no_verify_survives_failure`.
   b. A successful commit, including one with a failing post-commit hook: it resets.
      Proof: guard test `t8j_no_verify_resets_on_success`.
   c. Esc, or a fresh open after the popup was left any other way: it resets.
      Proof: test `t8j_no_verify_resets_on_close`.
   d. A successful external-editor round trip: it stays.
      Proof: guard test `t8j_no_verify_survives_editor`.
4. Signoff without a usable user.name and user.email shows an error and leaves the text unchanged.
   Proof: test `t8j_signoff_failure_is_shown`.

Must still work:
- Amend, reword, merge and revert commits.
- Message history and templates.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8j_ 2>&1 | grep -cE 't8j_.* ok$')" -ge 11

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8K: Popup Hints Match Their Keys

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8K: simple popups advertise the keys they handle, and `.` expands the command bar over them.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/gitui.rs
  - src/strings.rs
  - src/components/mod.rs
  - src/popups/*
READ_ONLY_REFS:
  - neb: BUG-0046 (part). Decision D9: the keys are right and the hints change
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No binding changes except the `.` pass-through. Command bar layout is BUG-0058 (Phase 9).

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of what a key does: the top popup's state (pending, credential prompt, text focus, mode) and user key config. Hints follow both.

1. Each hint names the key that does the action, in that state.
   Edge cases:
   a. Message popup: scrolling shows popup_up and popup_down.
      Proof: test `t8k_msg_hint_uses_popup_keys`.
   b. Push and push tags, not pending: close shows exit_popup. Pending: close is disabled.
      Proof: test `t8k_push_close_hint`.
   c. Pull and fetch have no close key outside the credential prompt: no close hint there.
      Proof: test `t8k_fetch_has_no_false_close`.
   d. A credential prompt is open in any of those four: its own hints.
      Proof: validator's trace.
   e. Checkout option: the descriptions talk about checkout, not reset.
      Proof: test `t8k_checkout_option_wording`.
   f. Options: up/down selects and left/right changes the value, with no tree wording.
      Proof: test `t8k_options_hint`.
   g. Log search, search mode: the search hints also appear in full help.
      Proof: test `t8k_search_hints_in_help`.
   h. Log search, commit-id mode: Esc is shown as back, not close.
      Proof: test `t8k_sha_mode_esc_is_back`.
2. The command-bar toggle works while a popup without focused text input is on top.
   Edge cases:
   a. No text input is focused (confirm, message, pickers, lists, diff views, search options): the bar toggles.
      Proof: test `t8k_dot_toggles_over_popup`.
   b. Text input is focused (commit, names, URLs, credentials, search text, fuzzy find, go to line): the input wins and the bar doesn't toggle.
      Proof: guard test `t8k_dot_stays_in_text_input`.
   c. A text popup or tab lies under the top popup: it never receives the key.
      Proof: test `t8k_dot_does_not_fall_through`.
   d. The top popup uses that same configured key for an action: the action wins.
      Proof: validator's trace.

Must still work:
- Modal popups consume every other key.
- Tab switch, quit and options stay off while a popup is open.
- The app snapshots, unchanged.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8k_ 2>&1 | grep -cE 't8k_.* ok$')" -ge 10

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8L: List and Diff Hints Match Their Keys

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8L: list and diff views offer exactly what their keys do.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/strings.rs
  - src/components/diff.rs
  - src/popups/branchlist.rs
  - src/popups/remotelist.rs
  - src/popups/inspect_commit.rs
  - src/popups/compare_commits.rs
  - src/popups/file_revlog.rs
  - src/tabs/revlog.rs
  - src/tabs/status.rs
READ_ONLY_REFS:
  - neb: BUG-0046 (rest), BUG-0068. Decision D9
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Left still scrolls a focused diff and still closes inspect and compare from the file list. The delete-remote key stays `r`.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of availability: selection, local/remote tab, configured remotes, focus, diff load, list refresh.

1. Branch list hints match its keys.
   Edge cases:
   a. Remote tab: rename is neither offered nor handled.
      Proof: test `t8l_no_rename_on_remote_tab`.
   b. Current branch: Enter and compare are enabled, as their keys work. Delete, merge and rebase are disabled.
      Proof: test `t8l_current_branch_hints`.
   c. Empty list: every action that needs a selection is disabled.
      Proof: test `t8l_empty_branch_hints`.
   d. Fetch depends on configured remotes, not remote branches. Zero remotes: disabled. A remote with no branches yet: enabled.
      Proof: test `t8l_fetch_uses_remotes`.
   e. View remotes is always offered. The reset description doesn't say "confirm reset".
      Proof: test `t8l_branch_static_hints`.
2. The remote list offers Add with zero remotes.
   Proof: test `t8l_add_remote_when_empty`.
3. Diff popup hints follow focus.
   Edge cases:
   a. Diff focused in inspect, compare or file history: back shows exit_popup.
      Proof: test `t8l_diff_back_is_exit`.
   b. File list focused in inspect or compare: Left is shown as close where it closes, and close isn't listed twice for one key.
      Proof: test `t8l_list_close_hints`.
   c. File history: list scrolling when the list is focused, the diff's own hints when the diff is.
      Proof: test `t8l_file_history_hints`.
4. The Log's find hint shows log_find, including when it is rebound apart from file_find.
   Proof: test `t8l_log_find_hint`.
5. In Status, the focus-diff key and hint share one rule.
   Edge cases:
   a. Loaded with zero lines (empty file, mode-only): disabled.
      Proof: test `t8l_zero_line_diff_not_focusable`.
   b. Loading, including a reload after an option change: enabled.
      Proof: guard test `t8l_loading_diff_focusable`.
   c. Loaded with lines: enabled.
      Proof: guard test `t8l_loaded_diff_focusable`.
   d. No file selected: disabled.
      Proof: validator's trace.

Must still work:
- 8D's confirmations and pending-state rule.
- t7j_focus_leaves_only_loaded_empty_diff and t7n_zero_line_diff_returns_focus, unchanged.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8l_ 2>&1 | grep -cE 't8l_.* ok$')" -ge 13

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8M: Commit Details Fit Small Terminals

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8M: commit and compare details keep the message and files visible on small terminals.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/commit_details/*
READ_ONLY_REFS:
  - neb: BUG-0050 (part). Decision D11
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Scroll behavior is STEP 8N.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of pane heights: the available rect (resize, search bar, command bar), commit content (committer, tags), focus, single or compare mode. Rows below exclude borders.

1. Pane sizes follow the content and the space.
   Edge cases:
   a. 80x24 app, committer and tags present, in the Log (with and without the search bar) and in inspect: every info line including tags, at least one message row and at least one file row are visible.
      Proof: test `t8m_details_fit_80x24`.
   b. Room to spare: keep the 40/60 split, or 60/40 with details focused, as far as case a's minimums allow. The minimums win over the percentages.
      Proof: guard test `t8m_large_split_kept`.
   c. Too short for everything: info clips from the bottom first. The message and files each keep one row, whichever is focused.
      Proof: test `t8m_info_gives_way`.
   d. No committer, no tags, or neither: info takes no rows for them.
      Proof: test `t8m_info_height_follows_content`.
   e. No commit, or it isn't loaded yet: the panes draw empty without a panic.
      Proof: validator's trace.
   f. Compare, with room for both infos (three rows each) and one file row: all are visible.
      Proof: guard test `t8m_compare_fits`.
   g. Compare, too short: the two infos shrink evenly and the files keep one row.
      Proof: test `t8m_compare_info_gives_way`.
   h. Too short even for those minimums, down to zero height: no panic.
      Proof: guard test `t8m_tiny_no_panic`.

Must still work:
- Up and Down move focus between message and files.
- The existing details tests and the app snapshots.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8m_ 2>&1 | grep -cE 't8m_.* ok$')" -ge 7

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8N: Scrolling Survives Resize

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 8N: scroll offsets stay valid on resize and small sizes.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/utils/scroll_vertical.rs
  - src/components/utils/scroll_horizontal.rs
  - src/components/syntax_text.rs
  - src/components/commit_details/details.rs
  - src/ui/stateful_paragraph.rs
  - src/strings.rs
READ_ONLY_REFS:
  - neb: BUG-0050 (rest)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Resetting the file viewer on load is STEP 8P.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of an offset: keys, draw (size and content length), move-to-visible, reset, focusing the details (jump to the bottom), setting a commit.

1. Draw clamps every offset to the content. The clamp wins over any other writer.
   Edge cases:
   a. The terminal grows or the content shrinks: vertical offset is at most the new maximum, and a selected row stays visible.
      Proof: test `t8n_vertical_clamps`.
   b. The same for horizontal offset.
      Proof: test `t8n_horizontal_clamps`.
   c. The file viewer: clamped in the same frame, with no blank frame and no u16 overflow.
      Proof: test `t8n_file_view_clamps_first_frame`.
   d. Zero size or empty content: offset 0 and no panic.
      Proof: guard test `t8n_empty_is_zero`.
2. Page keys never move backwards.
   Edge cases:
   a. Height 0 or not drawn yet: they don't move.
      Proof: test `t8n_page_zero_height`.
   b. Height 1: they move one line in their direction.
      Proof: test `t8n_page_one_row`.
   c. Height 2 or more: as today.
      Proof: existing `test_scroll_with_pageup_pagedown`.
3. Setting the commit in the details decides the message scroll.
   Edge cases:
   a. The same commit again (refresh, tags arriving): the user's scroll wins.
      Proof: test `t8n_same_commit_keeps_scroll`.
   b. A different commit, or none: scroll resets.
      Proof: guard test `t8n_new_commit_resets_scroll`.
   c. The details gain focus: the jump to the bottom wins, as today.
      Proof: validator's trace.
4. ellipsis_trim_start never returns more display columns than the width.
   Edge cases:
   a. Width 0, 1 or 2 with longer text, including wide characters.
      Proof: test `t8n_ellipsis_tiny_width`.
   b. Width 3 or more: the same output as today.
      Proof: guard test `t8n_ellipsis_normal_width`.

Must still work:
- Hunk jumps in the diff, and scrolling in every list using these helpers.
- The existing scroll tests and the app snapshots.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8n_ 2>&1 | grep -cE 't8n_.* ok$')" -ge 10

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8O: Marks and Column Widths

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8O: marks follow commits across batches and reloads, and columns line up for any text.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/components/commitlist.rs
  - src/components/utils/mod.rs
  - src/tabs/revlog.rs
  - src/tabs/stashlist.rs
READ_ONLY_REFS:
  - neb: BUG-0054 (rest). Decision D12
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Selection, restore and search precedence don't change (BUG-0067 and BUG-0069 are parked).

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of marks: the mark key, clear_marked, history clear, each loaded batch, load finish, set_commits, stash drop and pop.

1. Marks are by commit and ordered by position in the whole list.
   Edge cases:
   a. Marks on both sides of a 1200-commit batch boundary, made in either order: list order.
      Proof: test `t8o_marks_order_across_batches`.
   b. Commits are added above, or a reload reorders them: the same commits stay marked, in the new order.
      Proof: test `t8o_marks_follow_reload`.
   c. History is loading and a marked commit hasn't arrived: the mark stays.
      Proof: guard test `t8o_marks_survive_loading`.
   d. Loading finished successfully without it, including an empty history: the mark is dropped, whether or not a selection restore was pending.
      Proof: test `t8o_gone_mark_dropped`.
   e. A load that failed or never finished: marks stay. Only a successful finish drops them.
      Proof: validator's trace.
   f. The stash list (always complete) loses a stash, including after a partly failed multi-drop: that mark is dropped on that update.
      Proof: test `t8o_gone_stash_mark_dropped`.
   g. The mark key while no commit is selected (restore pending or empty list): no change.
      Proof: guard test `t8o_mark_without_selection`.
   h. Search highlighting turns on or off: marks don't change.
      Proof: validator's trace.
2. Widths are measured in display columns.
   Edge cases:
   a. A CJK or emoji string is truncated and padded to exactly the requested width, also when a wide character straddles the edge.
      Proof: test `t8o_align_wide_text`.
   b. Non-ASCII author, tag and branch names: the message column fills exactly the remaining width.
      Proof: test `t8o_message_width_uses_columns`.
   c. ASCII: the same output as today.
      Proof: existing `test_string_width_align`.

Must still work:
- Compare with one or two marks, copy of marked ids, multi-drop.
- All t7m and t7n tests, and the app snapshots.

Allowed test change: the mark-building helper and `impl Default for CommitList` in the tests may follow a changed mark type. No assertion changes.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8o_ 2>&1 | grep -cE 't8o_.* ok$')" -ge 8

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 8P: Files View Follows Its Revision

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 8P: the file view always shows its revision, handles an empty repo, and edits without a popup on top.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/gitui.rs
  - src/queue.rs
  - src/popup_stack.rs
  - src/strings.rs
  - src/tabs/files.rs
  - src/popups/revision_files.rs
  - src/components/revision_files.rs
  - src/components/syntax_text.rs
  - src/ui/syntax_text.rs
  - filetreelist/src/filetree.rs
READ_ONLY_REFS:
  - neb: BUG-0056 (rest), BUG-0072, BUG-0050 (viewer reset). Decisions D13, D14
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. A failed file listing still shows one error and doesn't retry in a loop (7L).

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 trial): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Writers of revision, tree, selection, viewer and focus: HEAD updates, popup open, tree-load results, --select-file, navigation, fuzzy find, highlight results, Left and Right.

1. The Files tab handles every HEAD state.
   Edge cases:
   a. Unborn: an empty tree, no "Loading", no error.
      Proof: test `t8p_unborn_not_loading`.
   b. Unborn becomes born: the files load.
      Proof: guard test `t8p_first_commit_loads`.
   c. Born becomes unborn: tree and viewer clear, and a result still in flight for the old commit loses.
      Proof: test `t8p_becomes_unborn_clears`.
   d. HEAD can't be read for another reason: one error (not one per update) and no "Loading".
      Proof: validator's trace.
2. When HEAD moves, the Files tab follows the selected path.
   Edge cases:
   a. The file still exists: it stays selected with its ancestors open, shows the new content, and scrolls to the top.
      Proof: test `t8p_head_move_follows_path`.
   b. The path is gone: select the top entry, clear the viewer, focus the tree.
      Proof: test `t8p_head_move_path_gone`.
   c. A directory is selected: it stays selected and the viewer is clear.
      Proof: validator's trace.
   d. The user changes the selection during loading: that path wins over the one selected when loading began.
      Proof: test `t8p_user_choice_during_load_wins`.
   e. --select-file on the first load: it wins.
      Proof: guard test `t8p_select_file_first_load`.
   f. The same HEAD again, loading or loaded: no reload, and selection and scroll stay.
      Proof: guard test `t8p_same_head_is_stable`.
   g. A tree result for an older revision arrives late: the current revision wins.
      Proof: validator's trace.
3. The viewer never shows another revision or file.
   Edge cases:
   a. The same path in another revision: content is loaded again.
      Proof: test `t8p_same_path_new_revision`.
   b. Another file: scroll starts at the top.
      Proof: test `t8p_new_file_scroll_top`.
   c. A highlight job for older content of the same path finishes late: the current content wins.
      Proof: test `t8p_stale_highlight_loses`.
   d. The popup opens on a different commit: top entry, clear viewer, tree focus. The same commit again: state stays.
      Proof: test `t8p_popup_new_commit_resets`.
4. The viewer can be focused only when it has lines.
   Edge cases:
   a. Nothing loaded, a directory, or a zero-line file: Right doesn't move focus there.
      Proof: test `t8p_empty_viewer_not_focusable`.
   b. Content, error text, or content still being highlighted: it can be focused.
      Proof: guard test `t8p_content_focusable`.
   c. A focused viewer becomes empty: focus returns to the tree.
      Proof: test `t8p_emptied_viewer_returns_focus`.
5. `e` in the revision-files popup edits in the open.
   Edge cases:
   a. The working-tree file exists: close the popup and everything stacked under it, switch to Status, then open the editor. Nothing reopens afterwards.
      Proof: test `t8p_edit_closes_stack`.
   b. It doesn't exist: show an error. Popup, stack and tab are unchanged.
      Proof: test `t8p_edit_missing_keeps_popup`.
   c. From the Files tab: as today.
      Proof: guard test `t8p_edit_from_tab`.
   d. A directory or nothing is selected: no effect.
      Proof: validator's trace.

Must still work:
- Blame and file history return to the file tree (6D).
- Fuzzy picks go to the view that opened the finder.
- Highlighting finishes while the tab is hidden (6E).
- The existing filetreelist tests.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t8p_ 2>&1 | grep -cE 't8p_.* ok$')" -ge 18

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

## Phase 9: Data-Loss and Push Fixes

### STEP 9A: Abort Undoes Only the Merge

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 9A: aborting a merge or revert works like `git reset --merge`: untracked files and unrelated unstaged edits survive, and an edit that can't be kept refuses the abort.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/merge.rs
  - asyncgit/src/sync/mod.rs
  - src/strings.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/merge.rs:35-50 (abort_pending_state)
  - asyncgit/src/sync/reset.rs:6-39 (reset_stage, reset_workdir)
  - src/tabs/status.rs:711-729 (can_abort_merge, revert_pending_state)
  - src/popups/confirm.rs:521-532 (abort prompts)
  - neb: BUG-0070 (incl. the Phase 8 review note on the deferred 8A attempt). Decision D1
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. `reset_workdir` and `reset_stage` keep their behavior (file discard in Status uses them). Abort rebase does not change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: after Abort merge or Abort revert, untracked files and unrelated unstaged edits are still there, the merge's changes are gone, and an edit that can't be kept refuses the abort with nothing changed.

Contract & Behavior:
Writers of the state this changes: the merge or revert (index entries, conflict stages, worktree files, MERGE_HEAD/REVERT_HEAD/MERGE_MSG), the user's edits before the abort, untracked and ignored files. `abort_pending_state(repo_path: &RepoPath) -> Result<()>` keeps its name and signature; both merge and revert abort call it.

1. Refusal checks come before any write. If one fails, nothing changes (index, worktree, MERGE_HEAD) and the error names the paths.
   Edge cases:
   a. A path whose index entry differs from HEAD (not a conflict) and whose worktree copy differs from that index entry: refuse. Error text: `cannot abort: local changes to {paths} would be lost`.
      Proof: test `t9a_edited_merge_file_refuses`.
   b. A type change between index and worktree on such a path (file vs directory, either way) is judged by content, not by "lstat found something": a path the merge turned into a directory, or a directory into a file, with no further user edit, is NOT an edit and does not refuse.
      Proof: tests `t9a_file_became_dir`, `t9a_dir_became_file`.
2. After the checks pass, every path whose index differs from HEAD goes back to HEAD, in index and worktree.
   Edge cases:
   a. A file the merge added, changed or deleted cleanly: removed, restored, or recreated to HEAD content.
      Proof: test `t9a_merge_changes_undone`.
   b. A conflicted path (stages 1-3): back to HEAD whatever the worktree holds (conflict markers or a partial resolution), as git does. Add/add conflict (no HEAD entry): file removed.
      Proof: test `t9a_conflict_restored`.
   c. File→directory and directory→file changes from the merge: the HEAD shape comes back, no leftover directory or file.
      Proof: tests `t9a_file_became_dir`, `t9a_dir_became_file`.
3. Everything else in the worktree is left alone.
   Edge cases:
   a. An untracked file (not in index, not in HEAD): survives with its content.
      Proof: test `t9a_untracked_survives`.
   b. An unstaged edit to a path whose index entry equals HEAD: survives.
      Proof: test `t9a_unrelated_edit_survives`.
   c. Ignored files: untouched.
      Proof: validator's trace.
4. Write order: worktree first, then the index, then the repo state is cleaned (MERGE_HEAD etc.). A failure while writing returns the error and leaves MERGE_HEAD in place so the Status tab still shows the merge. A second abort after such a failure may refuse on paths already restored; that is accepted (git behaves the same).
   Proof: validator's trace.
5. Revert abort behaves the same as merge abort.
   Proof: test `t9a_revert_abort_keeps_untracked` (revert that conflicts, untracked file present, abort → file kept, REVERT_HEAD gone).
6. The abort prompt tells the truth. `confirm_msg_revertchanges()` returns exactly: `Files it changed go back to HEAD. Untracked files and unrelated edits are kept. Are you sure?`
   Proof: POST_GATE grep.

Must still work:
- Abort is offered only in Merge and Revert state (`can_abort_merge`, `pending_revert`).
- `reset_workdir` / `reset_stage` callers in `src/tabs/status.rs` and `src/components/changes.rs`, and the existing `reset.rs` tests.
- `test_smoke` in merge.rs; abort rebase (`abort_pending_rebase`) and its prompt text.

Drops: none

Tests:
  In asyncgit/src/sync/merge.rs `mod tests`, real repos via `repo_init` / `write_commit_file`, entry point `abort_pending_state`.
  - `t9a_untracked_survives`: conflicting merge + untracked `notes.txt` -> after abort `notes.txt` exists with its content; MERGE_HEAD gone.
  - `t9a_unrelated_edit_survives`: unstaged edit to `other.txt` (not touched by the merge) + conflicting merge -> edit kept after abort.
  - `t9a_conflict_restored`: conflicted `test.txt` -> HEAD content, no conflict entries, index equals HEAD tree.
  - `t9a_merge_changes_undone`: merge (with one conflict, so it stops) that also adds `new.txt`, changes `b.txt`, deletes `c.txt` -> `new.txt` gone, `b.txt` and `c.txt` at HEAD content.
  - `t9a_edited_merge_file_refuses`: after the merge stops, edit the cleanly merged `b.txt` in the worktree -> Err naming `b.txt`; index, worktree and MERGE_HEAD unchanged.
  - `t9a_file_became_dir`: HEAD has file `a`, merged side has `a/x.txt` -> abort succeeds, `a` is the HEAD file.
  - `t9a_dir_became_file`: HEAD has `d/x.txt`, merged side has file `d` -> abort succeeds, `d/x.txt` back.
  - `t9a_revert_abort_keeps_untracked`: see item 5.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t9a_ 2>&1 | grep -cE 't9a_.* ok$')" -ge 8 && grep -qF 'Untracked files and unrelated edits are kept.' src/strings.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 9B: Discard-and-Switch Checks First, Leaves a Clean Target

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 9B: discard-and-switch refuses before touching anything when it can't finish, never deletes an un-indexed file, and leaves the index equal to the target with no pending merge state.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/branch/mod.rs
  - asyncgit/src/sync/mod.rs
  - src/popups/checkout_option.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/branch/mod.rs:440-658 (untracked_path_collides_with_tree, find_untracked_collisions, DiscardTarget, resolve_discard_target, apply_discard_target_head, checkout_branch_discard)
  - src/popups/checkout_option.rs:103-166 (handle_event, confirm_discard, open_discard_confirm), 464-700 (t8b tests)
  - neb: BUG-0071, BUG-0077, BUG-0078. Decisions D3, D15
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. "Keep local changes" checkout (`checkout_branch`, `checkout_remote_branch`) does not change. The confirmation and its stale guard (8E) do not change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a discard-and-switch either completes (target checked out, index equal to the target, no pending merge) or refuses with everything as it was; it never deletes or overwrites a file that isn't in the index.

Contract & Behavior:
Writers of the state this changes: worktree files, index, HEAD, the new local branch and its upstream config (remote targets), repo state files (MERGE_HEAD, REVERT_HEAD, CHERRY_PICK_HEAD, MERGE_MSG, rebase dirs). `checkout_branch_discard(repo_path: &RepoPath, branch: &BranchInfo) -> Result<()>` keeps its name and signature.

1. Every check that can refuse runs before the worktree or index is touched. On refusal: worktree, index, HEAD, branches, config and repo state are unchanged.
   Edge cases:
   a. A rebase or `git am` is in progress (any `Rebase*` or `ApplyMailbox*` repo state): refuse with `a rebase is in progress: abort it first`.
      Proof: test `t9b_rebase_refuses`.
   b. The target local branch is checked out in a linked worktree: refuse with `branch '{name}' is checked out at {worktree path}`.
      Proof: test `t9b_linked_worktree_refuses`.
   c. Remote target whose upstream can't be set (no fetch refspec of the remote maps that remote branch): refuse with the git error; no local branch is left behind.
      Proof: test `t9b_upstream_failure_refuses`.
   d. Remote target: the new local branch and its upstream are created as part of the checks, before the discard. If any later step fails, that branch is deleted again.
      Proof: validator's trace.
   e. Existing refusals stay: unborn HEAD, missing target, local name taken, untracked collision (8B).
      Proof: existing t8b tests.
2. A worktree file that is not in the index is never overwritten or deleted. It counts as a collision (refuse, message `untracked working tree file would be overwritten by checkout: {paths}`, as today) when the target tree has that path or a file at one of its parent dirs, OR when HEAD has the path (the forced checkout would rewrite or remove it). This includes files staged as deleted (`git rm --cached`).
   Edge cases:
   a. Staged-deleted file, edited, target also has the path: refuse.
      Proof: test `t9b_index_deleted_overwrite_refuses`.
   b. Staged-deleted file, edited, target lacks the path: refuse.
      Proof: test `t9b_index_deleted_remove_refuses`.
   c. Plain untracked file in neither HEAD nor target: survives the switch.
      Proof: existing `t8b_untracked_bystander_survives`.
   d. Ignored files: overwritten as today (`overwrite_ignored`), same as `git checkout -f`.
      Proof: validator's trace.
3. After a successful switch the index equals the target tree exactly.
   Edge cases:
   a. A staged edit whose worktree copy equals HEAD: not staged on the target.
      Proof: test `t9b_index_matches_target`.
   b. A staged new file deleted from disk: gone from the index.
      Proof: test `t9b_index_matches_target`.
4. Pending merge, revert or cherry-pick state is cleared after a successful switch (D15). The next commit on the target is a normal commit.
   Edge cases:
   a. Conflicting merge in progress, discard-and-switch: MERGE_HEAD and MERGE_MSG gone, repo state Clean, index has no conflict entries.
      Proof: test `t9b_merge_state_cleared`.
   b. A bisect in progress: the switch proceeds and the bisect state is kept (git checkout during bisect is normal).
      Proof: validator's trace.

Must still work:
- All five `t8b_` tests in src/popups/checkout_option.rs, unchanged.
- Both callers in checkout_option.rs (`handle_event`, `confirm_discard`) show the error and keep the popup state they have today on Err.
- The 8E confirmation and its stale guard; the branch list refresh after a switch.

Drops: none

Tests:
  In src/popups/checkout_option.rs `mod tests`, real repos, entry point `checkout_branch_discard` as the t8b tests call it.
  - `t9b_rebase_refuses`: a rebase stopped on a conflict + a tracked edit -> Err containing `a rebase is in progress`; edit, HEAD and rebase state unchanged.
  - `t9b_linked_worktree_refuses`: branch `feature` checked out in a linked worktree, tracked edit in the main tree -> Err naming `feature`; edit kept, HEAD unchanged.
  - `t9b_upstream_failure_refuses`: `refs/remotes/origin/topic` exists, `remote.origin.fetch` only maps `main`, tracked edit present -> Err; edit kept, no local `topic` branch, HEAD unchanged.
  - `t9b_index_deleted_overwrite_refuses`: `git rm --cached notes.txt`, edit it, target tracks `notes.txt` -> Err naming `notes.txt`; file content unchanged.
  - `t9b_index_deleted_remove_refuses`: same, target lacks `notes.txt` -> Err naming `notes.txt`; file still on disk.
  - `t9b_index_matches_target`: staged edit reverted on disk + staged new file deleted from disk -> after switch, status on the target is empty.
  - `t9b_merge_state_cleared`: conflicting merge in progress -> after switch, repo state Clean and no MERGE_HEAD.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t9b_ 2>&1 | grep -cE 't9b_.* ok$')" -ge 7 && test "$(cargo test --workspace --locked t8b_ 2>&1 | grep -cE 't8b_.* ok$')" -ge 5

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 9C: Push Credentials Come From the Target Remote

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 9C: every push (branch, remote-branch delete, remote-tag delete, push tags) decides whether it needs credentials, and which, from the push URL of the remote it actually goes to.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/cred.rs
  - asyncgit/src/sync/mod.rs
  - src/popups/push.rs
  - src/popups/push_tags.rs
  - src/app.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/cred.rs:70-231 (need_username_password*, extract_username_password*, ensure_no_control_chars)
  - src/popups/push.rs:92-240 (resolve_branch_remote, push, push_with_remote, delete_remote_*, start_push, push_to_remote)
  - src/popups/push_tags.rs:66-129 (push_tags, push_to_remote)
  - src/components/cred.rs:53-60 (set_cred, get_cred)
  - neb: BUG-0079
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Which remote a push goes to does not change (override, then branch remote, then default push remote). Fetch, pull and the tag list's remote-tag lookup keep their credential sources. src/app.rs: tests only.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a push never offers one remote's stored or URL credentials to another remote's host.

Contract & Behavior:
Writers of the push remote: `push_with_remote` / `delete_remote_branch` / `delete_remote_tag` (override), the branch's upstream remote, `remote.pushDefault`, the default remote, and `push_tags(remote)`. The credentials depend on all of them and must follow.

1. asyncgit/src/sync/cred.rs adds, re-exported from `sync`:
   - `pub fn need_username_password_for_push_remote(repo_path: &RepoPath, remote: &str) -> Result<bool>`
   - `pub fn extract_username_password_for_push_remote(repo_path: &RepoPath, remote: &str) -> Result<BasicAuthCredential>`
   Both use that remote's pushurl, falling back to its url. The URL control-character check (4A) applies. Unknown remote: Err. The existing functions keep their behavior.
   Edge cases:
   a. Named remote differs from the default and pushDefault: its own credentials.
      Proof: test `t9c_cred_from_named_remote`.
   b. Named remote has a pushurl: pushurl wins for both functions.
      Proof: test `t9c_cred_prefers_pushurl`.
   c. Named remote ssh while origin is https: no credentials needed.
      Proof: test `t9c_need_cred_named_remote`.
   d. Unknown remote name: Err.
      Proof: test `t9c_unknown_remote_errs`.
2. PushPopup resolves the target remote once, in `start_push`, before the credential check, and uses that same remote for the credential check, the credential lookup, the pre-push hook and the push, including after the credential prompt is submitted. A resolution failure shows the error, closes the popup and pushes nothing.
   Edge cases:
   a. Remote-tag delete to `fork` while the default remote is `origin`: fork's credentials.
      Proof: test `t9c_tag_delete_fork_creds`.
   b. Branch push whose upstream remote is `fork` while pushDefault is `origin`: fork's credentials.
      Proof: test `t9c_branch_push_upstream_creds`.
   c. Config changes between start and credential submit: the push still goes to the remote resolved at start.
      Proof: validator's trace.
3. PushTagsPopup takes credentials from the remote it pushes to (the `push_tags` argument; default remote only when none was given).
   Proof: test `t9c_push_tags_named_remote`.

Must still work:
- Cancelling the credential prompt cancels the push (5H); complete credentials push without a prompt.
- Delete the right remote branch (5B); all `t8f_` tests; the existing cred.rs tests.
- Fetch and pull use their current credential functions.

Drops: none

Tests:
  cred.rs tests are `#[serial]`, like the existing ones. Popup tests use a real repo with `origin` = a local bare-repo path and `fork` = `https://forkuser@fork.example.org/r.git`, and observe the credential prompt opening with username `forkuser`; no network is reached because the credential is incomplete.
  - `t9c_cred_from_named_remote`: origin `https://originuser:originpass@git.example.com/r.git`, fork `https://forkuser:forkpass@fork.example.org/r.git`, pushDefault origin -> extract for `fork` = forkuser/forkpass.
  - `t9c_cred_prefers_pushurl`: fork url `git@fork.example.org:r.git`, pushurl `https://pushuser@fork.example.org/r.git` -> need = true, extract username = pushuser.
  - `t9c_need_cred_named_remote`: origin https, fork `git@fork.example.org:r.git` -> need for fork = false, for origin = true.
  - `t9c_unknown_remote_errs`: `nosuch` -> both functions Err.
  - `t9c_tag_delete_fork_creds`: `delete_remote_tag("fork", "v1")` -> credential prompt visible with username forkuser.
  - `t9c_branch_push_upstream_creds`: `branch.master.remote = fork`, `remote.pushDefault = origin`, push master -> credential prompt visible with username forkuser.
  - `t9c_push_tags_named_remote`: `push_tags("fork")` -> credential prompt visible with username forkuser.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t9c_ 2>&1 | grep -cE 't9c_.* ok$')" -ge 7 && grep -qE 'pub fn need_username_password_for_push_remote' asyncgit/src/sync/cred.rs && grep -qE 'pub fn extract_username_password_for_push_remote' asyncgit/src/sync/cred.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 9D: Force-Push Refuses a Moved Branch

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 9D: the force-push confirmation pins the branch tip when it opens and refuses on Enter if the branch moved or vanished.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/confirm.rs
  - src/app.rs
READ_ONLY_REFS:
  - src/popups/confirm.rs:68-90 (PushRemoteKind, ConfirmGuard), 217-302 (open, confirm), 376-410 (verify_push_remote)
  - src/app.rs:2896-2959 (t8f_changed_remote_refuses: harness pattern)
  - neb: BUG-0080. Decision D2
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The remote check (8F) stays. Other guards (Repo, Branch, Submodule, push tags, remote-tag delete) do not change. src/app.rs: tests only.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a force-push confirmed after the branch moved pushes nothing and says the repo changed.

Contract & Behavior:
Writers of the branch tip while the prompt is open: other processes (commit, reset, branch -f, branch delete). Nothing inside gitui runs while the modal prompt is open.

1. Opening the `ForcePush` confirmation records the local branch's tip commit alongside the remote. If the tip can't be read, the prompt doesn't open and the error is shown, like other guard failures today.
   Proof: validator's trace.
2. On Enter, the tip is read again. Different commit or branch gone: refuse with `confirm_err_repo_changed()`; nothing is pushed. Same commit and same remote: the push runs as today.
   Edge cases:
   a. A new commit lands on the branch while the prompt is open: refuse; the remote branch keeps its old tip.
      Proof: test `t9d_moved_branch_refuses`.
   b. Nothing changed: the force-push runs and the remote gets the local tip.
      Proof: guard test `t9d_same_tip_pushes`.
   c. The remote changed (8F): still refuses.
      Proof: existing `t8f_changed_remote_refuses`.

Must still work:
- All `t8f_` tests and the force-push availability tests in src/tabs/status.rs.
- The prompt text (8F) is unchanged.

Drops: none

Tests:
  In src/app.rs tests, `make_test_app_with_rx` with `origin` = a local bare repo, master pushed with upstream, then one more local commit so force-push is offered.
  - `t9d_moved_branch_refuses`: open force-push, commit again via git2, Enter -> confirm and push popups hidden, error popup visible, origin master unchanged after draining work.
  - `t9d_same_tip_pushes`: open force-push, Enter -> after draining work, origin master equals the local tip.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t9d_ 2>&1 | grep -cE 't9d_.* ok$')" -ge 2

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 10: Discard-and-switch and abort follow-ups

### STEP 10A: A Bare Main Repo Doesn't Hold a Branch

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 10A: discard-and-switch from a linked worktree ignores the HEAD of a bare main repo, as git does, and still refuses a branch checked out in the main worktree or a sibling worktree.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/branch/mod.rs
  - src/popups/checkout_option.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/branch/mod.rs:521-580 (head_points_to, check_branch_not_checked_out_elsewhere), 691-774 (checkout_branch_discard)
  - src/popups/checkout_option.rs:357-388 (branch_info, head_branch_name), 730-738 (run_git), 793-835 (t9b_linked_worktree_refuses: harness pattern)
  - neb: BUG-0087
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Only check_branch_not_checked_out_elsewhere changes in asyncgit/src/sync/branch/mod.rs. The error text "branch '<name>' is checked out at <path>" stays. src/popups/checkout_option.rs: tests only.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: from a linked worktree of a bare repo, discard-and-switch to the branch the bare HEAD names works, like `git switch`.

Contract & Behavior:
State read, not written: the HEAD of the main repo (via the common dir) and of every linked worktree. This step changes no writer.

1. When the current repo is a linked worktree, the main repo's HEAD counts as "checked out" only if the main repo is not bare. A bare main repo is skipped; the scan of linked worktrees still runs.
   Edge cases:
   a. Main repo bare, its HEAD names the target, no worktree has it: the switch goes ahead.
      Proof: test `t10a_bare_main_allows`.
   b. Main repo bare, a sibling linked worktree has the target checked out: refuse naming that worktree's path; nothing changes.
      Proof: test `t10a_bare_sibling_refuses`.
   c. Main repo not bare, its worktree has the target checked out: refuse naming the main worktree's path; nothing changes.
      Proof: test `t10a_linked_to_main_refuses`.
   d. Current repo is the main worktree and a linked worktree has the target: refuse (9B).
      Proof: existing `t9b_linked_worktree_refuses`.

Must still work:
- Every `t8b_` and `t9b_` test in src/popups/checkout_option.rs.
- A local target that no worktree has checked out switches as today.

Drops: discard-and-switch from a linked worktree no longer refuses the branch a bare main repo's HEAD names (git parity).

Tests:
  In src/popups/checkout_option.rs tests, set up with the git CLI (`run_git`), local paths only. Each worktree gets one tracked edit before the call.
  - `t10a_bare_main_allows`: repo with one commit on master, `git clone --bare` it, `git -C <bare> worktree add <wt> -b work`; from <wt>, discard-and-switch to local master -> Ok; HEAD of <wt> is master; status of <wt> is empty.
  - `t10a_bare_sibling_refuses`: same bare setup plus `git -C <bare> worktree add <wt2> master`; from <wt>, discard-and-switch to master -> error containing "master" and <wt2>'s directory name; <wt> still on work with its edit.
  - `t10a_linked_to_main_refuses`: non-bare repo on master with `git worktree add <wt> -b feature`; from <wt>, discard-and-switch to master -> error containing "master"; <wt> still on feature with its edit; the main worktree is untouched.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t10a_ 2>&1 | grep -cE 't10a_.* ok$')" -ge 3 && grep -q 'is_bare()' asyncgit/src/sync/branch/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 10B: An Unchanged Staged Deletion Doesn't Block the Switch

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 10B: discard-and-switch treats a `git rm --cached` file whose disk content still matches its HEAD blob as a tracked change to discard, not as an untracked collision.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/branch/mod.rs
  - src/popups/checkout_option.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/branch/mod.rs:440-497 (untracked_path_collides_with_tree, find_untracked_collisions), 659-774 (apply_discard_checkout, checkout_branch_discard)
  - asyncgit/src/sync/merge.rs:115-150 (worktree_matches_index: how a disk file is compared to a blob id)
  - src/popups/checkout_option.rs:341-388 (write_and_commit, branch_info, head_branch_name), 878-979 (t9b_index_deleted_*, t9b_index_matches_target: harness pattern)
  - neb: BUG-0089. Decision D16
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Only find_untracked_collisions (and private helpers it needs) changes in asyncgit/src/sync/branch/mod.rs. The collision error text stays. asyncgit/src/sync/merge.rs is not edited. src/popups/checkout_option.rs: tests only.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: `git rm --cached a.txt` with a.txt unchanged no longer blocks discard-and-switch; an edited one still does.

Contract & Behavior:
State read, not written: the HEAD tree, the index and the worktree. The switch itself (apply_discard_checkout) is unchanged.

1. An un-indexed worktree path that HEAD has is not a collision when its disk content matches the HEAD entry: a regular file (HEAD mode 100644 or 100755) whose raw bytes hash to the HEAD blob id, or a symlink (HEAD mode 120000) whose target hashes to it. Such a path is skipped by both collision checks (HEAD and target tree). Anything else HEAD has stays a collision: different bytes, a different file type, or a gitlink entry. A read error is returned as an error before anything is written.
   Edge cases:
   a. Unchanged, the target has the path with other content: the switch goes ahead; the file has the target content.
      Proof: test `t10b_unchanged_overwrite_proceeds`.
   b. Unchanged, the target lacks the path: the switch goes ahead; the file is gone.
      Proof: test `t10b_unchanged_remove_proceeds`.
   c. Edited: refuse, naming it (9B).
      Proof: existing `t9b_index_deleted_overwrite_refuses`, `t9b_index_deleted_remove_refuses`.
   d. One unchanged and one edited: refuse; the error names the edited path and not the unchanged one; both files keep their content; HEAD unchanged.
      Proof: test `t10b_edited_beside_unchanged_refuses`.
   e. HEAD has a regular file, disk has a symlink at that path: refuse, naming it.
      Proof: test `t10b_type_change_refuses`.
   f. Raw bytes differ only by a content filter (e.g. autocrlf): refuse. This is the safe direction and is documented in a comment, not tested.
2. After a switch that skipped such a path, the status is empty: index, worktree and HEAD all equal the target.
   Proof: the status assertions in tests 1a and 1b.

Must still work:
- Every `t8b_` and `t9b_` test, including `t8b_untracked_bystander_survives` (an untracked file HEAD doesn't have survives) and `t8b_untracked_collision_changes_nothing`.

Drops: discard-and-switch no longer refuses a staged-deleted file whose content matches HEAD (9B item 2 narrowed, D16).

Tests:
  In src/popups/checkout_option.rs tests, `repo_init`, `write_and_commit`, `git rm --cached` via `run_git`, then call checkout_branch_discard.
  - `t10b_unchanged_overwrite_proceeds`: notes.txt "base" on master, branch other changes it to "other"; on master `git rm --cached notes.txt` -> Ok; HEAD other; notes.txt reads "other"; status empty.
  - `t10b_unchanged_remove_proceeds`: other lacks notes.txt, master has it as "master_notes"; `git rm --cached notes.txt` -> Ok; HEAD other; notes.txt doesn't exist; status empty.
  - `t10b_edited_beside_unchanged_refuses`: master has keep.txt and edit.txt; `git rm --cached` both; edit.txt rewritten "precious_edit" -> error containing "edit.txt" and not "keep.txt"; both files keep their content; HEAD master.
  - `t10b_type_change_refuses`: master has link.txt as a regular file; `git rm --cached link.txt`, replace it with a symlink (std::os::unix::fs::symlink) to a.txt -> error containing "link.txt"; link.txt is still a symlink; HEAD master.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t10b_ 2>&1 | grep -cE 't10b_.* ok$')" -ge 4

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 10C: A Switch That Moved HEAD Is Reported as Done

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 10C: once discard-and-switch has moved HEAD, a failed merge-state cleanup no longer rolls anything back or reports failure; the popup closes and warns. A failed set_upstream names itself in the error.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/branch/mod.rs
  - asyncgit/src/sync/mod.rs
  - src/popups/checkout_option.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/branch/mod.rs:499-519 (should_cleanup_state_after_discard), 659-774 (apply_discard_checkout, checkout_branch_discard), 1317-1382 (test_checkout_remote_branch: remote setup pattern)
  - asyncgit/src/sync/merge.rs:495-507 (make_conflicting_merge: conflicted merge pattern)
  - asyncgit/src/sync/mod.rs:38-45 (branch re-exports)
  - src/popups/checkout_option.rs:103-132 (handle_event, confirm_discard), 323-339 (popup_for), 837-876 (t9b_upstream_failure_refuses), 981-1013 (t9b_merge_state_cleared)
  - src/app.rs:1196-1198 (Action::CheckoutBranchDiscard -> confirm_discard)
  - neb: BUG-0088, TASK-0112. Decision D17
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The pre-checks (state, HEAD, target, worktrees, collisions) and their messages don't change. src/app.rs is not edited. The test seam below compiles only under #[cfg(test)].

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: the user is never told a switch failed when HEAD is already on the new branch, and the new branch is never deleted from under HEAD.

Contract & Behavior:
Writers, in order, inside checkout_branch_discard: create local branch (remote target), set_upstream, checkout_tree, index write, set_head, cleanup_state; and the rollback that deletes the created branch.

1. asyncgit/src/sync/branch/mod.rs: `pub enum DiscardOutcome { Switched, StateNotCleared(String) }`, re-exported from `asyncgit::sync`. `checkout_branch_discard` returns `Result<DiscardOutcome>`.
   - Every step succeeds: `Ok(DiscardOutcome::Switched)`.
   - cleanup_state fails after set_head succeeded: `Ok(DiscardOutcome::StateNotCleared(msg))` with msg exactly `switched to '<branch>', but could not clear the merge state: <error>`, where <branch> is the short local name switched to. Nothing is rolled back: the created branch stays, with its upstream, and HEAD stays on it.
   - Any failure before set_head succeeds: `Err`, and a branch created by this call is deleted (as today).
   Edge cases:
   a. Merge in progress, remote target, cleanup fails: StateNotCleared; HEAD on the new branch; branch exists with its upstream; worktree equals the target.
      Proof: test `t10c_cleanup_failure_keeps_switch`.
   b. Merge in progress, cleanup succeeds: Switched; MERGE_HEAD gone.
      Proof: `t9b_merge_state_cleared`, now also asserting `DiscardOutcome::Switched`.
   c. set_upstream fails: Err whose message starts `could not set upstream '<upstream>' for '<branch>': `; no local branch left; HEAD unchanged.
      Proof: `t9b_upstream_failure_refuses`, now asserting that message with upstream origin/topic and branch topic (TASK-0112).
   d. checkout_tree, index write or set_head fails: Err and branch deleted, as today. Not forced in a test; behavior unchanged.
2. Test seam: a #[cfg(test)], thread-local switch in asyncgit/src/sync/branch/mod.rs that makes the post-set_head cleanup return an error. Thread-local so parallel tests don't see it. It doesn't exist outside test builds and hides nothing at runtime.
3. src/popups/checkout_option.rs: both callers (handle_event's discard path and confirm_discard) finish through `pub(crate) fn discard_finished(&mut self, outcome: DiscardOutcome)`, which pushes `InternalEvent::Update(NeedsUpdate::ALL)`, hides the popup, and for StateNotCleared(msg) also pushes `InternalEvent::ShowErrorMsg` with text `checkout warning:\n<msg>`. handle_event still pushes SelectBranch as today. An Err still shows `checkout error:` (confirm_discard) or propagates (handle_event), with the popup open, as today.
   Edge cases:
   a. StateNotCleared: popup hidden; Update(ALL) queued; one ShowErrorMsg with the warning text.
      Proof: test `t10c_warning_closes_and_refreshes`.
   b. Switched: popup hidden; Update(ALL) queued; no ShowErrorMsg.
      Proof: test `t10c_switched_shows_no_warning`.

Must still work:
- Every `t8b_` and `t9b_` test (they unwrap or unwrap_err the result).
- The confirm flow: src/app.rs Action::CheckoutBranchDiscard calls confirm_discard unchanged.
- The rebase/am refusal (D15) and the merge/revert/cherry-pick cleanup on success.

Drops: checkout_branch_discard no longer returns an error (or deletes the new branch) when only the merge-state cleanup fails after HEAD moved; it returns StateNotCleared (D17).

Tests:
  - `t10c_cleanup_failure_keeps_switch` (asyncgit/src/sync/branch/mod.rs tests): bare remote + clone (test_checkout_remote_branch pattern) with remote branch origin/topic; a conflicted merge in progress in the clone; seam on -> Ok(StateNotCleared(msg)); msg starts "switched to 'topic'"; HEAD -> refs/heads/topic; local topic has upstream origin/topic.
  - `t10c_warning_closes_and_refreshes` (src/popups/checkout_option.rs tests): `popup_for` any branch, discard_finished(StateNotCleared("switched to 'topic', but could not clear the merge state: boom")) -> !is_visible(); draining the queue gives Update(ALL) and exactly one ShowErrorMsg equal to "checkout warning:\nswitched to 'topic', but could not clear the merge state: boom".
  - `t10c_switched_shows_no_warning`: same, discard_finished(Switched) -> hidden; Update(ALL); no ShowErrorMsg.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t10c_ 2>&1 | grep -cE 't10c_.* ok$')" -ge 3 && grep -qE 'pub enum DiscardOutcome' asyncgit/src/sync/branch/mod.rs && grep -q 'could not set upstream' src/popups/checkout_option.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 10D: Abort Keeps a Populated Submodule

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 10D: aborting a merge leaves a non-empty directory at a merge-added gitlink path in place, like `git reset --merge`, and still removes an empty one.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/merge.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/merge.rs:93-150 (collect_index_entries, worktree_matches_index), 264-378 (abort_pending_state), 495-507 (make_conflicting_merge)
  - neb: BUG-0090. Decision D1
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The refusal rules and message ("cannot abort: local changes to <paths> would be lost") don't change. Restore of HEAD paths, the index reset and cleanup_state don't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a submodule the merge added and the user initialized survives abort, with everything in it.

Contract & Behavior:
Writers in abort_pending_state: removal of merge-added paths, checkout of HEAD paths, index reset, cleanup_state. Only the removal changes.

1. A merge-added path (not in HEAD) whose index entry is a gitlink (mode 160000) at stage 0 or at any conflict stage, and that is a directory on disk: removed only if empty; a non-empty directory is left untouched (it shows as untracked afterwards, as with git). Its index entry is still dropped, and abort succeeds. Every other merge-added path is removed as today.
   Edge cases:
   a. Gitlink at stage 0, directory populated: kept with its contents; index lacks the path; state Clean.
      Proof: test `t10d_populated_submodule_kept`.
   b. Gitlink at stage 0, directory empty or missing: no directory left; abort succeeds.
      Proof: test `t10d_empty_submodule_dir_removed`.
   c. Gitlink in conflict (modify/delete: HEAD deleted it, the merged branch changed it), directory populated: kept; index lacks the path.
      Proof: test `t10d_conflicted_submodule_kept`.
   d. A regular file at a stage-0 gitlink path: refuse as today (worktree doesn't match the index).
      Proof: unchanged code path; existing refusal test `t9a_edited_merge_file_refuses` covers the rule.

Must still work:
- Every `t9a_` test in asyncgit/src/sync/merge.rs, including `t9a_file_became_dir` and `t9a_dir_became_file`.
- An empty parent directory left by a removal is still pruned.

Drops: abort no longer deletes a populated directory at a merge-added submodule path; it stays as an untracked directory (git parity).

Tests:
  In asyncgit/src/sync/merge.rs tests, build gitlink entries through git2 index entries (mode 0o160000, id = any existing commit id); no network, no `git submodule`. "Populated" = the test writes sub/.git (a file) and sub/work.txt "keep".
  - `t10d_populated_submodule_kept`: feature adds gitlink sub and changes test.txt; master changes test.txt; merge -> conflict on test.txt; populate sub; abort -> Ok; sub/work.txt reads "keep"; index has no sub; state Clean; test.txt reads master's content.
  - `t10d_empty_submodule_dir_removed`: same, sub left empty (create it if the merge didn't) -> Ok; sub doesn't exist.
  - `t10d_conflicted_submodule_kept`: base has gitlink sub; feature points it at another commit; master removes it; merge -> conflict on sub; populate sub; abort -> Ok; sub/work.txt reads "keep"; index has no sub; state Clean.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test "$(cargo test --workspace --locked t10d_ 2>&1 | grep -cE 't10d_.* ok$')" -ge 3

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 11A: Discard Runs Only Through Its Confirmation

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 11A: the checkout-options popup has one discard path (Enter on Discard -> ConfirmAction -> confirm_discard); the unreachable discard arm in handle_event is gone and the t8b tests drive the real key path.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/checkout_option.rs
READ_ONLY_REFS:
  - src/popups/checkout_option.rs:103-192 (discard_finished, handle_event, confirm_discard, open_discard_confirm), 280-320 (Component::event)
  - src/app.rs:1196-1197 (Action::CheckoutBranchDiscard -> confirm_discard)
  - src/components/utils/mod.rs:15-27 (try_or_popup: pushes ShowErrorMsg("{msg}\n{err}"))
  - src/popups/create_branch.rs:234 (building an Enter key Event in tests)
  - neb: TASK-0117 (context). Decision D18
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. asyncgit doesn't change. Non-test behavior visible from keys doesn't change: Enter on "Keep local changes" still checks out, pushes Update(ALL) and SelectBranch and hides; Enter on Discard still opens the confirmation and runs nothing; Esc still hides. No user-visible string changes.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: the only code that discards and switches is confirm_discard, and every discard test reaches it the way a user does.

Contract & Behavior:
Writers of the worktree/HEAD from this popup: `checkout()` (Keep, unchanged) and `checkout_branch_discard` (Discard). After this step the non-test code calls `checkout_branch_discard(` exactly once, inside `confirm_discard`. Writers of popup visibility and the queue: event (Esc, Enter), handle_event (Keep only), open_discard_confirm, confirm_discard / discard_finished; none change behavior.

1. src/popups/checkout_option.rs, non-test code: handle_event no longer has a Discard branch. Enter on Discard keeps going through open_discard_confirm as today.
   Edge cases:
   a. Enter on Discard, branch still exists: queue gets exactly one `ConfirmAction(Action::CheckoutBranchDiscard(<fresh BranchInfo>))`; HEAD, worktree and index unchanged; popup still visible.
      Proof: test `t11a_enter_on_discard_asks_first`.
   b. Enter on Discard, target branch deleted since open: ShowErrorMsg "checkout error:\nbranch 'vanished' no longer exists"; no ConfirmAction; popup visible; nothing changed.
      Proof: test `t8b_missing_target_changes_nothing` (rerouted).
   c. Enter on Discard with no branch set: popup hides, nothing queued (today's open_discard_confirm).
      Proof: unchanged code path.
   d. Enter on Keep: unchanged (checkout, Update(ALL), SelectBranch, hide).
      Proof: unchanged code path; FORBIDDEN_SCOPE.
2. Test helper in `mod tests`: `fn enter_and_confirm(popup: &mut CheckoutOptionPopup) -> Vec<InternalEvent>`. Sends Enter (from `SharedKeyConfig::default()`) through `Component::event`, drains the queue, and if a `ConfirmAction(Action::CheckoutBranchDiscard(b))` was queued calls `popup.confirm_discard(&b)` and drains again. Returns every drained event except that ConfirmAction, in order.
3. The t8b tests that called `popup.handle_event()` on the Discard option now call `enter_and_confirm`, keeping their names, setup and repo assertions:
   - success cases (`t8b_discard_switch_succeeds`, both halves of `t8b_untracked_bystander_survives`): popup hidden; same file/HEAD/status assertions as today.
   - refusal cases: popup visible; exactly one ShowErrorMsg starting "checkout error:\n"; same "nothing changed" assertions as today. `t8b_untracked_collision_changes_nothing` also asserts that message contains "collide.txt". `t8b_missing_target_changes_nothing` asserts the message in 1b.

Must still work:
- Every t8b_, t8k_, t9b_, t10a_, t10b_, t10c_ test in src/popups/checkout_option.rs (t9b/t10a/t10b call asyncgit directly; t10c calls discard_finished directly; both stay as they are).
- src/app.rs Action::CheckoutBranchDiscard still calls confirm_discard (signature unchanged).

Drops: the Discard arm of `handle_event`, which ran the discard without a confirmation and pushed SelectBranch afterwards. Unreachable from keys (Enter on Discard always opens the confirmation), so no user-visible behavior is lost.

Tests:
  In src/popups/checkout_option.rs `mod tests`, using `popup_for`, `write_and_commit`, `branch_info`, `head_branch_name` as today.
  - `t11a_enter_on_discard_asks_first`: master a.txt "base"; branch other with a.txt "other"; back on master, a.txt edited to "local_edit"; popup_for(other); send Enter through `Component::event` (no confirm_discard call) -> queue holds exactly one ConfirmAction(CheckoutBranchDiscard) naming "other"; popup visible; HEAD master; a.txt reads "local_edit".
  - rerouted t8b tests as in item 3.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn enter_and_confirm' src/popups/checkout_option.rs && grep -q 'fn t11a_enter_on_discard_asks_first' src/popups/checkout_option.rs && test "$(sed '/^mod tests {/,$d' src/popups/checkout_option.rs | grep -c 'checkout_branch_discard(')" -eq 1

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 11B: The Merge-State Warning Is Tested on the Real Path

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 11B: a gitui test drives Enter on Discard -> confirm_discard with asyncgit's cleanup failure switched on and sees the "checkout warning" popup, via a new asyncgit `test-hooks` feature that only gitui's dev-dependency enables.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/Cargo.toml
  - Cargo.toml
  - asyncgit/src/sync/branch/mod.rs
  - src/popups/checkout_option.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/branch/mod.rs:716-762 (FAIL_CLEANUP_STATE, cleanup_repo_state, apply_discard_checkout), 1581-1670 (t10c_cleanup_failure_keeps_switch)
  - src/popups/checkout_option.rs:103-114 (discard_finished), 148-158 (confirm_discard), 1016-1049 (t9b_merge_state_cleared: merge-state setup)
  - asyncgit/src/lib.rs:11-44 (crate lints: forbid(missing_docs), clippy::cargo, pedantic, nursery)
  - neb: TASK-0117. Decision D19
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Cargo.lock doesn't change. Production behavior of checkout_branch_discard and DiscardOutcome doesn't change. Non-test code in src/popups/checkout_option.rs doesn't change. gitui's [dependencies] and [features] tables don't change; asyncgit's default features don't change.

[PRE_GATE]
grep -q 'fn enter_and_confirm' src/popups/checkout_option.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: dropping the outcome in confirm_discard fails a test.

Contract & Behavior:
Writers of the cleanup-failure switch (thread-local, default false): asyncgit's `t10c_cleanup_failure_keeps_switch` (sets it, guard resets) and the new public setter. Each test that sets it resets it on exit, panic included.

1. asyncgit/Cargo.toml: new feature `test-hooks = []`, not in `default`.
2. asyncgit/src/sync/branch/mod.rs: the switch and its check in `cleanup_repo_state` compile under `cfg(any(test, feature = "test-hooks"))`, so a build without the feature has neither. New `#[doc(hidden)] pub fn set_fail_cleanup_state(fail: bool)` with a doc comment, compiled only with `feature = "test-hooks"`, reachable as `asyncgit::sync::branch::set_fail_cleanup_state`. When on, `cleanup_repo_state` fails with "simulated cleanup_state failure" as today.
   Edge cases:
   a. Switch never set: discard behaves as today.
      Proof: every existing t9b_/t10_ test passes unchanged.
   b. Switch set on one test thread: other test threads are unaffected (thread-local).
      Proof: unchanged storage; parallel `cargo test` run in POST_GATE.
3. Cargo.toml (gitui): `[dev-dependencies]` gains `asyncgit = { path = "./asyncgit", default-features = false, features = ["test-hooks"] }`; table stays alphabetical.
4. src/popups/checkout_option.rs tests: new test below, using `enter_and_confirm` (STEP 11A: sends Enter, runs confirm_discard on the queued ConfirmAction, returns the other queued events).
   Edge cases:
   a. Cleanup fails after HEAD moved: popup hidden; one Update(ALL); exactly one ShowErrorMsg equal to "checkout warning:\nswitched to 'target', but could not clear the merge state: simulated cleanup_state failure"; HEAD on target; .git/MERGE_HEAD still exists.
      Proof: test `t11b_warning_through_confirm`.
   b. Cleanup succeeds on the same setup: popup hidden; no ShowErrorMsg; MERGE_HEAD gone.
      Proof: test `t11b_clean_switch_through_confirm`.

Must still work:
- `t10c_cleanup_failure_keeps_switch` (asyncgit) and `t10c_warning_closes_and_refreshes`, `t10c_switched_shows_no_warning`, `t9b_merge_state_cleared` (gitui).
- `cargo build --release` without the feature (not run by the gate; the cfg in item 2 guarantees it).

Drops: none

Tests:
  In src/popups/checkout_option.rs `mod tests`. Setup for both = `t9b_merge_state_cleared`'s: a.txt base; branch side changes a.txt; branch target; master changes a.txt; `git merge side` stops on conflict; repo_state Merge; popup_for(target).
  - `t11b_warning_through_confirm`: set the switch on with a drop guard that turns it off; `enter_and_confirm` -> results in 4a.
  - `t11b_clean_switch_through_confirm`: switch untouched; `enter_and_confirm` -> results in 4b.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE '^test-hooks = \[\]' asyncgit/Cargo.toml && grep -q 'pub fn set_fail_cleanup_state' asyncgit/src/sync/branch/mod.rs && grep -q 'fn t11b_warning_through_confirm' src/popups/checkout_option.rs && grep -q 'fn t11b_clean_switch_through_confirm' src/popups/checkout_option.rs && git diff --quiet HEAD -- Cargo.lock

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 11C: Unchanged-File Check Streams the Hash

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 11C: discard-and-switch hashes an untracked-in-HEAD regular file without reading it whole into memory; which files block the switch doesn't change.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/branch/mod.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/branch/mod.rs:464-544 (worktree_matches_tree_entry, find_untracked_collisions), 770-850 (checkout_branch_discard), 1189-1250 (tests_checkout: test helpers)
  - neb: BUG-0091. Decision D16
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The symlink branch, the dir/symlink-vs-file refusals, the "no content filters (raw bytes)" rule and the collision error message don't change. find_untracked_collisions doesn't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a `git rm --cached` multi-hundred-MB file no longer costs its size in memory during discard-and-switch.

Contract & Behavior:
No repo state is written by this function; it only reads. The one reader that changes is the regular-file (0o100644/0o100755) arm.

1. worktree_matches_tree_entry, regular-file arm: hash the on-disk file as a blob with libgit2's streamed, unfiltered file hash (`git2::Oid::hash_file(ObjectType::Blob, path)`) instead of `std::fs::read` + `hash_object`. Result: true exactly when the raw bytes hash to the HEAD entry's blob id, as today. An I/O error is still returned as an error.
   Edge cases:
   a. File larger than any read buffer (1 MiB + 1 byte), unchanged: matches; discard-and-switch proceeds; the file keeps its content; status clean.
      Proof: test `t11c_large_unchanged_proceeds`.
   b. Same file with only its last byte changed: no match; discard-and-switch refuses with an error naming the file; HEAD still master.
      Proof: test `t11c_large_last_byte_refuses`.
   c. Empty file, unchanged: matches; proceeds.
      Proof: test `t11c_empty_unchanged_proceeds`.
   d. Path is now a directory or symlink: refuses as today.
      Proof: unchanged code path (`t10b_type_change_refuses` in src/popups/checkout_option.rs).

Must still work:
- t10b_ tests in src/popups/checkout_option.rs (unchanged overwrite/remove proceeds, edited refuses, type change refuses).
- t8b_ untracked-collision refusals.

Drops: none

Tests:
  New `mod tests_discard_hash` in asyncgit/src/sync/branch/mod.rs, using `crate::sync::tests::{repo_init, write_commit_file}`. "Untrack" = remove the path from the repo index with git2 (`Index::remove_path` + `write`), the same index state as `git rm --cached`.
  - `t11c_large_unchanged_proceeds`: commit big.txt = "a" repeated 1_048_577 times on master; create branch other and commit b.txt there; back on master; untrack big.txt; `checkout_branch_discard` to local other -> Ok(Switched); HEAD other; big.txt unchanged.
  - `t11c_large_last_byte_refuses`: same, then rewrite big.txt with its last byte "b" -> Err whose text contains "big.txt"; HEAD master; big.txt still ends in "b".
  - `t11c_empty_unchanged_proceeds`: same as the first with big.txt empty -> Ok(Switched).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'Oid::hash_file' asyncgit/src/sync/branch/mod.rs && grep -q 'fn t11c_large_unchanged_proceeds' asyncgit/src/sync/branch/mod.rs && grep -q 'fn t11c_large_last_byte_refuses' asyncgit/src/sync/branch/mod.rs && grep -q 'fn t11c_empty_unchanged_proceeds' asyncgit/src/sync/branch/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 11D: Abort With a Missing Submodule Dir Is Tested

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 11D: tests pin abort's handling of a missing merge-added path: a missing gitlink directory doesn't block the abort; a missing merge-added regular file still refuses.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/merge.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/merge.rs:129-166 (worktree_matches_index), 195-249 (find_blocking_local_changes), 314-380 (abort_pending_state), 851-953 (commit_gitlink, t10d tests)
  - neb: TASK-0118. Decision D1
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Only `mod tests` in asyncgit/src/sync/merge.rs changes; no non-test code changes. (Both edge cases below are today's behavior; this step only adds tests.)

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: reverting the missing-gitlink rule in worktree_matches_index fails a test.

Contract & Behavior:
No writer changes. The condition "merge-added path missing on disk" covers two states; each gets a test.

1. asyncgit/src/sync/merge.rs tests:
   Edge cases:
   a. Merge-added gitlink at stage 0, directory missing: abort Ok; sub doesn't exist; index has no sub; state Clean; test.txt reads master's content.
      Proof: test `t11d_missing_submodule_dir_aborts` (fails if the missing-path arm of worktree_matches_index returns false for a gitlink).
   b. Merge-added regular file at stage 0, deleted by the user: abort refuses with "cannot abort: local changes to <path> would be lost" naming it; state still Merge (git reset --merge refuses an unstaged change to a path that differs between HEAD and the index).
      Proof: test `t11d_missing_merge_added_file_refuses`.

Must still work:
- Every t9a_ and t10d_ test in asyncgit/src/sync/merge.rs.

Drops: none

Tests:
  In asyncgit/src/sync/merge.rs `mod tests`, using `repo_init`, `write_commit_file`, `commit_gitlink`, `merge_branch` as the t10d tests do.
  - `t11d_missing_submodule_dir_aborts`: t10d_empty_submodule_dir_removed's setup; after the merge remove sub if it exists and assert it doesn't; abort -> results in 1a.
  - `t11d_missing_merge_added_file_refuses`: feature adds added.txt and changes test.txt; master changes test.txt; merge -> conflict on test.txt; delete added.txt; abort -> Err containing "added.txt"; repo_state Merge.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t11d_missing_submodule_dir_aborts' asyncgit/src/sync/merge.rs && grep -q 'fn t11d_missing_merge_added_file_refuses' asyncgit/src/sync/merge.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 12: Amber theme foundation

### STEP 12A: The Default Theme Is Amber

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12A: Theme::default() is the amber-on-black palette, and an old-format theme file that leaves fields out still loads, with the missing fields taking the new defaults.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/style.rs:12-39 (Theme fields), 280-327 (load_patch, load_old_theme, save_patch, init), 330-361 (Default), 363-401 (test_smoke)
  - src/main.rs:35-43 (dead_code and clippy pedantic/nursery are denied)
  - neb: FEAT-0002 (AUDIT_REPORT P3-01). Plan Locked Decisions: styling tokens
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No Theme field is added, removed, renamed or retyped (theme.ron compatibility). The `syntax` default stays DEFAULT_SYNTAX_THEME. The order in Theme::init (patch first, then old format, else default) does not change. No #[allow] attributes.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a user with no theme.ron sees the amber palette; every existing theme.ron (patch format or old full format) still loads.

Contract & Behavior:
1. src/ui/style.rs palette constants: private `const`s of type Color for the tokens Default uses, named AMBER_PRIMARY Rgb(255,176,0), AMBER_BRIGHT Rgb(255,216,102), AMBER_DIM Rgb(153,99,0), AMBER_DARK Rgb(92,58,0), AMBER_ALERT Rgb(255,85,0), PANEL_BG Rgb(12,8,0), GREEN_ADD Rgb(127,217,98), SELECTION_BG Rgb(42,26,0). Every const is used (dead_code is denied); BG_BLACK is not added until the frame-paint step uses it.
2. Theme::default() field values:
   selected_tab AMBER_BRIGHT; command_fg AMBER_PRIMARY; selection_bg SELECTION_BG; selection_fg AMBER_BRIGHT; use_selection_fg true; cmdbar_bg PANEL_BG; disabled_fg AMBER_DIM; diff_line_add GREEN_ADD; diff_line_delete AMBER_ALERT; diff_file_added GREEN_ADD; diff_file_removed AMBER_ALERT; diff_file_moved AMBER_BRIGHT; diff_file_modified AMBER_PRIMARY; commit_hash AMBER_BRIGHT; commit_time AMBER_DIM; commit_author AMBER_PRIMARY; danger_fg AMBER_ALERT; push_gauge_bg AMBER_DARK; push_gauge_fg AMBER_BRIGHT; tag_fg AMBER_BRIGHT; branch_fg AMBER_PRIMARY; line_break "¶"; block_title_focused AMBER_BRIGHT; syntax DEFAULT_SYNTAX_THEME.
3. Theme gets `#[serde(default)]` so the old full-format loader accepts a file that leaves fields out; each missing field takes its Theme::default() value.
   Writers of Theme state (none of these change except as stated):
   a. Theme::default(): the values in item 2.
   b. Theme::init with a patch-format file: fields named in the patch override item 2; unnamed fields keep item 2.
   c. Theme::init with an old full-format file (every field present): the file's values win for every field; save_patch then rewrites it as a patch of every field that differs from item 2, so a user's old ANSI colors are kept, not replaced by amber.
   d. Theme::init with an old-format file that leaves fields out: named fields win, missing fields take item 2 (new with this step).
   e. Theme::init with a missing or unparseable file: item 2, with the existing log::error line.
4. THEMES.md: a table of the 24 fields and their default hex values (or `true` / `"¶"` / the syntax name), a line saying theme.ron only needs the fields it changes, and that old full-format files are converted on first load.

Must still work:
- test_smoke in src/ui/style.rs, unchanged.
- Every caller of Theme::default() and Theme::init (src/app.rs, src/gitui.rs, src/main.rs, src/components/diff.rs, src/components/commitlist.rs tests): no signature changes.
- The three insta snapshots (TestBackend's Display prints symbols only, so colors don't reach them).

Drops:
- Users with no theme.ron no longer get colors that follow their terminal's ANSI palette; the default is fixed RGB amber. A theme.ron restores any field.

Tests:
  In src/ui/style.rs `mod tests`, with tempfile::NamedTempFile as test_smoke does.
  - `t12a_default_is_amber`: Theme::default() -> each of the 24 fields equals item 2 (compare the Rgb values, not the const names).
  - `t12a_partial_old_theme_loads`: file `(selection_bg: "Black", line_break: "~")` -> Theme::init gives selection_bg Color::Black and line_break "~", and every other field equals Theme::default(); a second Theme::init on the same path gives the same 24 values. (Whichever loader accepts the file, the result is this.)
  - `t12a_bad_file_gives_default`: file `not ron` -> Theme::init equals Theme::default() field for field.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'serde(default)' src/ui/style.rs && grep -q 'fn t12a_default_is_amber' src/ui/style.rs && grep -q 'fn t12a_partial_old_theme_loads' src/ui/style.rs && grep -q 'fn t12a_bad_file_gives_default' src/ui/style.rs && grep -q 'FFB000' THEMES.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 12B: Focused Borders and Scrollbar Tracks Use Theme Colors

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12B: a focused block's border is drawn in a theme color instead of the terminal default, and the scrollbar track is drawn in a theme color; both colors are new theme.ron fields.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - src/ui/scrollbar.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/style.rs:12-52 (Theme fields, scroll_bar_pos, block)
  - src/ui/scrollbar.rs:20-142 (Scrollbar style_bar/style_pos, draw_scrollbar)
  - src/popups/externaleditor.rs:176-182 (uses block(true) as a body style too)
  - neb: FEAT-0003 (AUDIT_REPORT P3-02, focused block and track part only)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No existing Theme field is removed, renamed or retyped. Scrollbar geometry and symbols (DOUBLE_VERTICAL, DOUBLE_HORIZONTAL, FULL, positions) don't change. block(false) doesn't change. No helper without a production caller (dead_code is denied); commandbar_key, commandbar_splitter, section_header and info_title are not added here.

[PRE_GATE]
grep -q 'serde(default)' src/ui/style.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: focused panes and popups get an amber border, and scrollbar tracks are dark amber, all overridable in theme.ron.

Contract & Behavior:
1. src/ui/style.rs: two new Theme fields, `border_focused_fg: Color` (default Rgb(255,176,0)) and `scroll_track_fg: Color` (default Rgb(92,58,0)). They're in ThemePatch like every field.
   Writers: Theme::default() (the values above); a patch naming them overrides; a patch not naming them keeps the defaults; an old full-format file without them loads with the defaults (12A's serde(default)).
2. `Theme::block(&self, focus: bool) -> Style`: focus true -> fg border_focused_fg; focus false -> unchanged (fg disabled_fg).
3. New `Theme::scroll_bar_track(&self) -> Style`: fg scroll_track_fg.
4. src/ui/scrollbar.rs draw_scrollbar: the track cells use theme.scroll_bar_track(); the position cell still uses scroll_bar_pos().
5. THEMES.md: both fields in the defaults table.

Must still work:
- test_smoke and the t12a_ tests (t12a_default_is_amber covers the 24 original fields; these two are extra).
- Every caller of block(true) keeps compiling unchanged. ExternalEditorPopup's body text, which uses block(true) as its style, now renders in border_focused_fg; that's accepted until the popup migration step.
- Scrollbar early returns (height or width <= 2, max == 0) unchanged.

Drops: none

Tests:
  - `t12b_focused_border_uses_theme` (src/ui/style.rs): Theme::default().block(true) == Style::default().fg(Rgb(255,176,0)); block(false) == Style::default().fg(Rgb(153,99,0)).
  - `t12b_patch_sets_border_and_track` (src/ui/style.rs): patch file `(border_focused_fg: Some("Green"), scroll_track_fg: Some("Red"))` -> block(true).fg Some(Color::Green), scroll_bar_track().fg Some(Color::Red); a patch file `(selection_bg: Some("Black"))` -> both keep their defaults.
  - `t12b_scrollbar_track_styled` (src/ui/scrollbar.rs `mod tests`): Terminal with TestBackend 3x10, draw_scrollbar(f, f.area(), &theme, 10, 0, Orientation::Vertical) with Rc::new(Theme::default()) -> every `║` cell in the right column has fg Rgb(92,58,0), and the one `█` cell has fg Rgb(42,26,0).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn scroll_bar_track' src/ui/style.rs && grep -q 'border_focused_fg' THEMES.md && grep -q 'fn t12b_focused_border_uses_theme' src/ui/style.rs && grep -q 'fn t12b_patch_sets_border_and_track' src/ui/style.rs && grep -q 'fn t12b_scrollbar_track_styled' src/ui/scrollbar.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 12C: Shared Plain Blocks With Padded Titles

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12C: ui::styled_block and ui::popup_block build every shared list, dialog and popup block: plain borders, titles padded as " {title} ", focus colors from the theme, and popups on the panel background.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/mod.rs
  - src/ui/style.rs
  - src/ui/scrolllist.rs
  - src/components/mod.rs
  - src/popups/mod.rs
  - THEMES.md
  - src/snapshots/gitui__gitui__tests__app_loading.snap
  - src/snapshots/gitui__gitui__tests__app_loading_finished.snap
READ_ONLY_REFS:
  - src/ui/scrolllist.rs:57-75 (draw_list), src/components/mod.rs:287-301 (dialog_paragraph), src/popups/mod.rs:72-97 (popup_paragraph, the Thick border)
  - Callers: src/components/status_tree.rs:352,397 (draw_list); src/components/commit_details/details.rs:331,370 and compare_details.rs:140,153 (dialog_paragraph); src/popups/confirm.rs:115-150 (popup_paragraph)
  - src/gitui.rs:234-289 (gitui_starts, the snapshots); src/components/commit_details/mod.rs:429-500 (t8m tests find rows by title text)
  - neb: TASK-0007 (AUDIT_REPORT P3-03)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Callers of draw_list, dialog_paragraph and popup_paragraph keep their call sites unchanged (signatures stay). Blocks built elsewhere (commitlist, diff, branchlist, the other popups) are not migrated here. src/snapshots/gitui__gitui__tests__app_log_tab_showing_one_commit.snap does not change. No #[allow] attributes.

[PRE_GATE]
grep -q 'fn scroll_bar_track' src/ui/style.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: the shared builders draw one consistent block shape, and a reader sees padded titles on the Status tab panes, commit details and confirm popups.

Contract & Behavior:
1. src/ui/style.rs: new Theme field `panel_bg: Color` (default Rgb(12,8,0)), in ThemePatch, and `Theme::popup(&self) -> Style` = bg panel_bg. Writers as for 12B's fields: default, patch override, old-format file without it gets the default.
2. src/ui/mod.rs: `pub fn styled_block<'a>(title: &str, theme: &Theme, focused: bool) -> Block<'a>`: Borders::ALL, BorderType::Plain, border_style theme.block(focused), title " {title} " styled theme.title(focused).
   Edge cases:
   a. Empty title: no title is set (the top border is all `─`, no "  ").
   b. Title longer than the inner width: ratatui clips it; no panic; corners stay.
3. src/ui/mod.rs: `pub fn popup_block<'a>(title: &str, theme: &Theme, focused: bool) -> Block<'a>`: styled_block plus style theme.popup() (panel background).
4. Migrations: draw_list and dialog_paragraph use styled_block; popup_paragraph with block = true uses popup_block, so the confirm popup's border goes from Thick to Plain. popup_paragraph with block = false is unchanged.
5. Snapshots app_loading and app_loading_finished: only rows 8 and 13 change. "┌Unstaged Changes" becomes "┌ Unstaged Changes " and "┌Staged Changes" becomes "┌ Staged Changes ", each row losing two `─` so its width stays 90. Every other row is byte-identical.
6. THEMES.md: panel_bg in the defaults table.

Must still work:
- gitui_starts and every gitui.rs screen test; the t8m_ tests in src/components/commit_details/mod.rs (they find rows with contains, which padding keeps).
- Confirm popup sizing in src/popups/confirm.rs (it depends on width only, not on border type).
- status_tree's scroll tests at Rect 10x5 (src/components/status_tree.rs:600-683): no panic with a clipped title.

Drops:
- The confirm popup's thick border (┏━┓) becomes a plain one (┌─┐).

Tests:
  In src/ui/mod.rs `mod tests` (add one if missing), rendering into Terminal::new(TestBackend::new(w, h)) and reading cells; theme = Theme::default().
  - `t12c_styled_block_pads_title`: styled_block("Files", &theme, true) in 20x3 -> row 0 is exactly "┌ Files ───────────┐"; cell (0,0) fg Rgb(255,176,0); cell (2,0) fg Rgb(255,216,102) with BOLD. With focused false -> cell (0,0) fg Rgb(153,99,0).
  - `t12c_empty_title_not_padded`: styled_block("", &theme, false) in 20x3 -> row 0 is "┌" + 18 `─` + "┐".
  - `t12c_long_title_clipped`: styled_block("Unstaged Changes", &theme, true) in 10x3 -> row 0 starts with "┌ Uns", ends with "┐", 10 cells, no panic.
  - `t12c_popup_block_plain_on_panel`: popup_block("Confirm", &theme, true) in 20x4 -> cell (0,0) is "┌" (not "┏"); cell (1,1) bg Rgb(12,8,0).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'pub fn styled_block' src/ui/mod.rs && grep -q 'pub fn popup_block' src/ui/mod.rs && grep -q 'panel_bg' THEMES.md && grep -q '┌ Unstaged Changes ' src/snapshots/gitui__gitui__tests__app_loading_finished.snap && grep -q 'fn t12c_styled_block_pads_title' src/ui/mod.rs && grep -q 'fn t12c_empty_title_not_padded' src/ui/mod.rs && grep -q 'fn t12c_long_title_clipped' src/ui/mod.rs && grep -q 'fn t12c_popup_block_plain_on_panel' src/ui/mod.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 12D: Attention Blocks Come From the Theme

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12D: the Status tab's pending-state block and the log search block are built by ui::attention_block with a theme color, replacing the hardcoded yellow border and red text.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/mod.rs
  - src/ui/style.rs
  - src/tabs/status.rs
  - src/tabs/revlog.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/style.rs:276-278 (static attention_block, Color::Yellow)
  - src/tabs/status.rs:287-314 (draw_repo_state, Color::Red body), src/tabs/revlog.rs:433-451 (search block)
  - src/ui/mod.rs (styled_block from STEP 12C)
  - neb: FEAT-0003 (attention part), TASK-0007
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The text shown (repo_state_text, "Pending <state>", the search title and counts) and the layout areas don't change. No #[allow] attributes.

[PRE_GATE]
grep -q 'pub fn styled_block' src/ui/mod.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: attention blocks are AMBER_ALERT by default and overridable, with padded titles like every other block.

Contract & Behavior:
1. src/ui/style.rs: new Theme field `attention_fg: Color` (default Rgb(255,85,0)), in ThemePatch; writers as for 12B's fields. New `Theme::attention_block_style(&self) -> Style` = fg attention_fg. The static `Theme::attention_block()` is removed.
2. src/ui/mod.rs: `pub fn attention_block<'a>(title: &str, theme: &Theme) -> Block<'a>`: Borders::ALL, BorderType::Plain, border_style theme.attention_block_style(), title " {title} " styled theme.title(true); empty title -> no title (same rule as styled_block).
3. src/tabs/status.rs draw_repo_state: block from attention_block with the "Pending {state:?}" title; body text style theme.text_danger() instead of Color::Red. A Clean state still draws nothing.
4. src/tabs/revlog.rs search block: built by attention_block with the same title text as today.
5. THEMES.md: attention_fg in the defaults table.

Must still work:
- Status tab tests and revlog search tests that look for "Pending" or the search title text (padding keeps contains matches).
- The status tab still shows the pending block only when repo state isn't Clean.

Drops:
- The yellow attention border and red pending-state text: they become attention_fg and danger_fg (both AMBER_ALERT by default).

Tests:
  - `t12d_attention_block_uses_theme` (src/ui/mod.rs): attention_block("Pending Merge", &Theme::default()) in 30x3 -> row 0 starts with "┌ Pending Merge ", cell (0,0) fg Rgb(255,85,0).
  - `t12d_patch_sets_attention_fg` (src/ui/style.rs): patch file `(attention_fg: Some("Yellow"))` -> attention_block_style().fg Some(Color::Yellow).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'pub fn attention_block' src/ui/mod.rs && grep -q 'fn attention_block_style' src/ui/style.rs && grep -q 'attention_fg' THEMES.md && grep -q 'fn t12d_attention_block_uses_theme' src/ui/mod.rs && grep -q 'fn t12d_patch_sets_attention_fg' src/ui/style.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 12E: Discard Confirm Is Tested Through the App

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 12E: app-level tests drive discard-and-switch through App's ConfirmAction dispatch, so removing the branch-list refresh or the warning path in app.rs fails a test.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/app.rs
  - src/popups/msg.rs
READ_ONLY_REFS:
  - src/app.rs:1181-1201 (process_confirmed_repo_action, the whole CheckoutBranchDiscard arm), 1513-1545 (make_test_app, send_key!), 1559-1588 (create_diverged_branch, open_branch_popup_on), 2118-2185 (t8e_discard_asks_first), 3200-3214 (render_app)
  - src/popups/branchlist.rs:611-650 (switch_to_selected_branch: dirty tree -> CheckoutOption), 309-321 (update_branches)
  - src/popups/checkout_option.rs:103-135 (discard_finished, confirm_discard), 1552-1623 (setup_merge_conflict_for_target, t11b_warning_through_confirm and its FailCleanupGuard)
  - src/popups/msg.rs:22-24, 186-211 (MsgPopup msg field, show_error)
  - neb: TASK-0123. Decisions D2, D15, D17, D19
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Only `mod tests` in src/app.rs changes. In src/popups/msg.rs only a #[cfg(test)] accessor is added. No production behavior changes.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: the app.rs CheckoutBranchDiscard arm is covered: deleting its update_branches call fails t12e_discard_refreshes_open_branch_list, and losing the warning on the way to MsgPopup fails t12e_discard_warning_through_app.

Contract & Behavior:
No writer changes. The arm's condition "branch list visible" covers two states: visible (refresh, test 1) and hidden (no refresh needed, already covered by t8e_discard_asks_first, which opens the picker directly).

1. src/popups/msg.rs: `#[cfg(test)] pub(crate) fn message(&self) -> &str` returning the stored message text.
2. src/app.rs tests:
   Edge cases:
   a. Branch list open, dirty tree, discard confirmed: HEAD is the target, the checkout picker is closed, the branch list is still visible and lists a branch created while the confirm was open.
      Proof: `t12e_discard_refreshes_open_branch_list` (fails if the update_branches call in the arm is removed: nothing else refreshes the list, since NeedsUpdate::ALL doesn't reach update_branches).
   b. Repo in a conflicted merge, cleanup forced to fail: HEAD is the target, MERGE_HEAD still exists, the picker is closed, and MsgPopup is visible with exactly "checkout warning:\nswitched to 'target', but could not clear the merge state: `simulated cleanup_state failure`" (Error::Generic prints its cause in backticks).
      Proof: `t12e_discard_warning_through_app`.

Must still work:
- Every t8e_ test in src/app.rs; every t8b_, t11a_, t11b_ test in src/popups/checkout_option.rs.
- The cleanup-failure switch is thread-local and reset by a drop guard, as in t11b_warning_through_confirm, so it can't leak into other tests.

Drops: none

Tests:
  In src/app.rs `mod tests`, using make_test_app, send_key!, commit_file, create_diverged_branch, open_branch_popup_on and render_app.
  - `t12e_discard_refreshes_open_branch_list`: base commit; branch "other" diverged on a.txt; a.txt dirty. open_branch_popup_on(app, kc, "other"); Enter -> checkout_option_popup visible; move_down; Enter -> confirm_popup visible. Create branch "zz-late-branch" at HEAD with git2; render_app(&app, 80, 24) doesn't contain it. Enter -> HEAD == other's commit; checkout_option_popup hidden; select_branch_popup visible; render_app(&app, 80, 24) contains "zz-late-branch".
  - `t12e_discard_warning_through_app`: setup as setup_merge_conflict_for_target (branches "side" and "target" from c2; master's c3 conflicts with side on a.txt; `git merge side` stops with RepoState::Merge). App via make_test_app; checkout_option_popup.open(<"target" BranchInfo from get_branches_info>); move_down; Enter -> confirm visible. Set asyncgit::sync::branch::set_fail_cleanup_state(true) under a drop guard that sets it false. Enter -> results in 2b, read via msg_popup.message().

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn message' src/popups/msg.rs && grep -q 'fn t12e_discard_refreshes_open_branch_list' src/app.rs && grep -q 'fn t12e_discard_warning_through_app' src/app.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 13: Theme compatibility

### STEP 13A: The Scrollbar Thumb Has Its Own Color

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 13A: a new scroll_thumb_fg theme field colors the scrollbar position marker (amber default #FFD866, brighter than the #5C3A00 track), and the theme-equality test helper compares every Theme field.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - src/ui/scrollbar.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/style.rs:21-53 (Theme struct, Patch derive), 55-66 (popup, scroll_bar_pos, scroll_bar_track), 302-349 (load_patch, load_old_theme, save_patch, init), 352-387 (Default), 428-468 (assert_theme_eq), 470-501 (t12a_default_is_amber), 503-521 (t12a_partial_old_theme_loads)
  - src/ui/scrollbar.rs:131-189 (draw_scrollbar, t12b_scrollbar_track_styled)
  - neb: BUG-0094, TASK-0130. Decision D23
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No other Theme field changes value. Theme::init's load order and save_patch's diff base stay as they are (13B changes them). The Scrollbar widget's symbols and layout don't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: on the default theme the scrollbar position marker (█) is drawn in #FFD866 over a #5C3A00 track, a theme.ron can set it with scroll_thumb_fg, and a Theme field that assert_theme_eq doesn't compare fails to compile.

Contract & Behavior:
State changed: Theme.scroll_thumb_fg (new). Writers: Theme::default, a patch-format theme.ron (Theme::apply), an old full-format theme.ron (load_old_theme, #[serde(default)]), and save_patch (the old-format conversion).

1. src/ui/style.rs:
   - New field `scroll_thumb_fg: Color`. In theme.ron it is written `scroll_thumb_fg: Some("<color>")` like every other patch field.
   - Theme::default() sets it to Color::Rgb(255, 216, 102). Every other default stays as it is.
   - `scroll_bar_pos()` returns `Style::default().fg(self.scroll_thumb_fg)`. selection_bg no longer affects the thumb.
   - assert_theme_eq compares every Theme field (29), and is written so that adding a field to Theme without comparing it is a compile error (for example: destructure both Themes with no `..`).
   - t12a_default_is_amber also asserts border_focused_fg Rgb(255, 176, 0), scroll_track_fg Rgb(92, 58, 0), panel_bg Rgb(12, 8, 0), attention_fg Rgb(255, 85, 0) and scroll_thumb_fg Rgb(255, 216, 102).
   Edge cases:
   a. No theme file: thumb is Rgb(255, 216, 102).
   b. Patch file sets scroll_thumb_fg: that color wins, whatever selection_bg is.
   c. Patch file sets only selection_bg: thumb stays Rgb(255, 216, 102).
   d. Old full-format file without scroll_thumb_fg: thumb is the default; the converted patch file loads back to the same theme on every field (t12a_partial_old_theme_loads, now through the full assert_theme_eq).
2. src/ui/scrollbar.rs: draw_scrollbar code doesn't change; t12b_scrollbar_track_styled now expects the █ cell at Rgb(255, 216, 102).
3. THEMES.md: list scroll_thumb_fg next to scroll_track_fg with its default and one example line.

Must still work:
- Vertical and horizontal scrollbars in every list, diff and text view (draw_scrollbar is their only styling path).
- Every existing theme test in src/ui/style.rs (t12a_, t12b_, t12c_, t12d_, test_smoke) and diff.rs test_line_break.
- dead_code is denied crate-wide: scroll_thumb_fg is read by scroll_bar_pos.

Drops:
- The scrollbar thumb no longer follows selection_bg; it uses scroll_thumb_fg (13B restores the follow for theme files that resolve against the classic colors).

Tests:
  In src/ui/scrollbar.rs `mod tests` (TestBackend 3x10, draw_scrollbar max 10, pos 0, Vertical) and src/ui/style.rs `mod tests`.
  - `t12b_scrollbar_track_styled` (changed): Theme::default() -> every ║ cell fg Rgb(92, 58, 0); exactly one █ cell, fg Rgb(255, 216, 102).
  - `t13a_thumb_color_from_patch`: Theme::init on a temp patch file `(scroll_thumb_fg: Some("Cyan"))` -> the █ cell fg is Cyan and ║ cells stay Rgb(92, 58, 0); Theme::init on `(selection_bg: Some("Black"))` -> █ cell fg Rgb(255, 216, 102).
  - `t12a_default_is_amber` (extended): the five assertions in item 1.
  - `t12a_partial_old_theme_loads`, `t12a_bad_file_gives_default`: unchanged code, now comparing all 29 fields through assert_theme_eq; both pass.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'scroll_thumb_fg: Color' src/ui/style.rs && grep -q 'fn t13a_thumb_color_from_patch' src/ui/scrollbar.rs && grep -q 'scroll_thumb_fg' THEMES.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13B: Existing Theme Files Keep Their Look
* **Restaged:** 1

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 13B: a theme.ron that exists fills the fields it leaves unset from the classic gitui colors (launch defaults) unless it says base: Some("amber"), so existing patch and old-format files render as they did before Phase 12.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - src/ui/scrollbar.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/style.rs:21-53 (Theme struct), 302-349 (load_patch, load_old_theme, save_patch, init), 352-387 (Default), 389-627 (tests)
  - src/ui/scrollbar.rs:197-235 (t12b_scrollbar_track_styled, t13a_thumb_color_from_patch: the only scrollbar code that may change is the t13a expectations, item 4)
  - `git show 389ae89b:src/ui/style.rs` (launch Default impl, block(), attention_block()) and `git show 389ae89b:src/ui/scrollbar.rs` (launch track and thumb styles): the classic values
  - src/main.rs:175 (Theme::init(&cliargs.theme)), src/gitui.rs:249, 392 (Theme::init(&PathBuf::new()) in tests), src/components/diff.rs:1017-1045 (test_line_break uses Theme::init)
  - THEMES.md:1-70
  - neb: BUG-0092. Decisions D22, D23
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. In src/ui/scrollbar.rs only the t13a_thumb_color_from_patch expectations change (item 4); draw_scrollbar and t12b_scrollbar_track_styled stay as they are. Theme::default() keeps every amber value (the tests in src/ui/mod.rs, src/ui/scrollbar.rs, src/app.rs and src/components/commitlist.rs rely on it). Theme::init keeps its signature. No file is written except by the existing old-format conversion. COLORTERM is not read (13C).

[PRE_GATE]
grep -q 'scroll_thumb_fg: Color' src/ui/style.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a user who had `(selection_bg: Some("LightBlue"))` in theme.ron before Phase 12 sees exactly the launch colors again, with LightBlue selection, and can opt into amber with base: Some("amber").

Contract & Behavior:
State changed: the Theme that Theme::init returns. Writers: Theme::default (amber), Theme::classic (new), the patch path (load_patch + apply), the old-format path (load_old_theme + save_patch), the unreadable-file path, the missing-file path, and the thumb-follow rule (item 3g).

1. src/ui/style.rs: `pub fn classic() -> Self` (called by init, so no dead_code). Values:
   - The 24 launch fields: exactly the values of `impl Default for Theme` at 389ae89b.
   - border_focused_fg, scroll_track_fg, panel_bg: Color::Reset (launch set no color there; confirm with git show).
   - attention_fg: Color::Yellow (launch attention_block() hard-coded it).
   - scroll_thumb_fg: the classic selection_bg (launch thumb was selection_bg).
2. theme.ron gains a `base` key, read from patch-format files: `base: Some("amber")` or `base: Some("classic")`. Absent means classic. Any other string logs a warning, counts as classic, and the file's other fields still apply.
3. Theme::init(theme_path), by the state of the file:
   a. Patch-format file, base absent or "classic": Theme::classic() with the file's fields applied.
   b. Patch-format file, base "amber": Theme::default() with the file's fields applied.
   c. Old full-format file: fields it names keep their values, fields it omits take classic values. It is converted to patch format as today. The written file loads back (rule a) to the same Theme on all 29 fields.
   d. A conversion write that fails: the loaded theme from c is used, the warning is logged as today.
   e. File exists but can't be read or parsed as either format: Theme::classic(), error logged, file untouched.
   f. File missing (NotFound, including the empty path tests pass): Theme::default(), as today. 13C changes this state.
   g. Thumb follow: in a and c, when the file doesn't set scroll_thumb_fg, scroll_thumb_fg equals the resolved selection_bg. In b and f it keeps the base's value. A file that sets scroll_thumb_fg always wins.
   Edge cases:
   - `()` (empty patch): Theme::classic().
   - Patch sets selection_bg LightBlue only: classic everywhere, selection_bg and scroll_thumb_fg LightBlue.
   - `(base: Some("amber"), selection_bg: Some("Black"))`: amber everywhere, selection_bg Black, scroll_thumb_fg Rgb(255, 216, 102).
   - Old full-format `(selection_bg: "Black", line_break: "~")`: classic elsewhere, selection_bg and scroll_thumb_fg Black, line_break "~"; the second init reads the converted file and gives the same Theme.
4. Existing tests whose partial-file halves assumed amber fills change to classic expectations: t12b_patch_sets_border_and_track (partial: border Reset, track Reset), t12c_panel_bg_default_patch_and_old_format (old file: popup bg Reset), t12d_patch_sets_attention_fg (partial: Yellow), test_smoke (selected_tab equals Theme::classic().selected_tab), t12a_partial_old_theme_loads (expected built from Theme::classic() as in item 3 edge cases). t12a_bad_file_gives_default is replaced by t13b_bad_file_gives_classic. Their default and override halves keep their amber and override expectations. In src/ui/scrollbar.rs, t13a_thumb_color_from_patch loads two patch files with no base, so both now resolve against classic: `(scroll_thumb_fg: Some("Cyan"))` -> ║ cells Color::Reset, █ cell Cyan; `(selection_bg: Some("Black"))` -> ║ cells Color::Reset, █ cell Black (thumb follows selection_bg, item 3g).
5. THEMES.md: say that a theme.ron fills unset fields from the classic gitui colors, that `base: Some("amber")` fills them from amber instead, show both lines, and say an unreadable file falls back to classic.

Must still work:
- `-t <name>.ron` preset files (e.g. Catppuccin) load as before: they have no base, so they resolve against classic, as at launch.
- src/main.rs startup and the gitui.rs snapshot tests (empty path -> missing -> amber; snapshots carry symbols, not colors).
- diff.rs test_line_break (patch `(line_break: Some("+"))` -> "+").
- Every Theme::default() user in tests.
- dead_code: classic() and the base key both have a production reader.

Drops:
- Patch files written by Phase 12 builds' conversion (diffed against amber) now resolve against classic and lose their amber fills; adding base: Some("amber") restores them.
- A theme.ron that exists but can't be read or parsed gives the classic theme instead of amber (launch behavior).

Tests:
  In src/ui/style.rs `mod tests`, files via NamedTempFile, compared with assert_theme_eq.
  - `t13b_classic_matches_launch`: Theme::classic() asserted field by field with literal values copied from 389ae89b (a comment names the commit), plus the five values in item 1.
  - `t13b_patch_without_base_is_classic`: `(selection_bg: Some("LightBlue"))` -> Theme { selection_bg: LightBlue, scroll_thumb_fg: LightBlue, ..Theme::classic() }; `()` -> Theme::classic().
  - `t13b_patch_base_amber`: `(base: Some("amber"), selection_bg: Some("Black"))` -> Theme { selection_bg: Black, ..Theme::default() }.
  - `t13b_patch_base_classic_and_unknown`: `(base: Some("classic"))` -> Theme::classic(); `(base: Some("neon"), tag_fg: Some("Red"))` -> Theme { tag_fg: Red, ..Theme::classic() }.
  - `t13b_patch_thumb_wins`: `(selection_bg: Some("LightBlue"), scroll_thumb_fg: Some("Cyan"))` -> scroll_thumb_fg Cyan, selection_bg LightBlue, rest classic.
  - `t13b_bad_file_gives_classic`: file "not ron" -> Theme::classic(); file content unchanged afterwards.
  - `t13b_missing_file_is_amber`: a path inside a tempdir that doesn't exist -> Theme::default().
  - `t12a_partial_old_theme_loads` (changed): first and second init both equal the old-format edge case in item 3.
  - The item 4 tests pass with their changed expectations, including `t13a_thumb_color_from_patch` in src/ui/scrollbar.rs (`mod tests`, same name, same two files, new expected colors).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t13a_thumb_color_from_patch' src/ui/scrollbar.rs && grep -q 'fn classic' src/ui/style.rs && grep -q 'fn t13b_classic_matches_launch' src/ui/style.rs && grep -q 'fn t13b_patch_without_base_is_classic' src/ui/style.rs && grep -q 'fn t13b_patch_base_amber' src/ui/style.rs && grep -q 'fn t13b_patch_base_classic_and_unknown' src/ui/style.rs && grep -q 'fn t13b_patch_thumb_wins' src/ui/style.rs && grep -q 'fn t13b_bad_file_gives_classic' src/ui/style.rs && grep -q 'fn t13b_missing_file_is_amber' src/ui/style.rs && grep -q 'base: Some("amber")' THEMES.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 13C: Amber Only on Truecolor Terminals
* **Restaged:** 2

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 13C: with no theme file, gitui uses the amber theme only when COLORTERM says truecolor or 24bit and the classic colors otherwise; README and THEMES describe the rule and how to switch.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - THEMES.md
  - README.md
  - src/ui/scrollbar.rs (only the `Theme::init(&....to_path_buf())` test call sites near lines 214, 221, and only if clippy flags them)
  - src/components/diff.rs (only the `Theme::init(&....to_path_buf())` test call site near line 1031, and only if clippy flags it)
READ_ONLY_REFS:
  - src/ui/style.rs:302-349 (load_patch, init and the 13B resolution), 389-end (tests, t13b_missing_file_is_amber)
  - src/main.rs:175, src/gitui.rs:249, 392 (Theme::init callers)
  - README.md:255-275, THEMES.md:1-20
  - neb: BUG-0093, TASK-0136. Decision D21
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Theme::init takes `&Path` (see MUTATION_SPEC 1); src/main.rs and src/gitui.rs don't change. No `#[allow(clippy::ptr_arg)]`. Resolution of an existing file (13B states a-e) ignores COLORTERM. No test calls std::env::set_var or remove_var. assets/ and CHANGELOG.md don't change.

[PRE_GATE]
grep -q 'fn classic' src/ui/style.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: on a terminal without 24-bit color and no theme.ron, gitui looks like classic gitui; on a truecolor terminal it is amber; a theme.ron decides for itself.

Contract & Behavior:
State changed: the missing-file result of Theme::init (13B state f). Its only writer is the new COLORTERM rule; the other states keep their 13B writers.

1. src/ui/style.rs:
   - `fn init_for(theme_path: &Path, colorterm: Option<&str>) -> Self` holds the resolution and `pub fn init(theme_path: &Path) -> Self` calls it with `std::env::var("COLORTERM").ok()` (a non-UTF-8 value counts as unset). Both take `&Path`, not `&PathBuf`: crate lints deny `clippy::ptr_arg`, which fires on a `&PathBuf` parameter that only delegates. Callers that pass `&PathBuf` (main.rs:175, gitui.rs:249 and 392, `&missing`, `&path`) still compile by deref coercion. If clippy's `unnecessary_to_owned` flags a test call written `Theme::init(&x.path().to_path_buf())`, change it to `Theme::init(x.path())` (style.rs, scrollbar.rs, diff.rs test sites only).
   - Missing file: if colorterm, trimmed, equals "truecolor" or "24bit" ignoring ASCII case -> Theme::default() (amber). Unset, empty or any other value ("256color", "yes") -> Theme::classic().
   - Existing file: exactly the 13B rules; colorterm is ignored, so base: Some("amber") gives amber on any terminal.
   Edge cases:
   a. Missing file, Some("truecolor"), Some("24bit"), Some(" TrueColor "): amber.
   b. Missing file, None, Some(""), Some("256color"): classic.
   c. `(base: Some("amber"))` with None: amber. `(tag_fg: Some("Red"))` with Some("truecolor"): classic with tag_fg Red.
   d. Unreadable file with Some("truecolor"): classic (13B state e).
2. Tests: t13b_missing_file_is_amber is replaced by the t13c missing-file tests below, which call init_for and never read the real environment.
3. THEMES.md (top, replacing "default on light terminal") and README.md (the theme section around line 267): the default is amber on terminals that set COLORTERM=truecolor or 24bit, and the classic gitui colors otherwise; an existing theme.ron fills from classic unless it sets base: Some("amber"); on a light-background truecolor terminal, put `(base: Some("classic"))` in theme.ron. assets/light-theme.png stays, captioned as the classic theme on a light terminal.

Must still work:
- src/main.rs startup (unchanged file; `&cliargs.theme` coerces to `&Path`).
- gitui.rs snapshot tests under any COLORTERM (empty path -> missing file; snapshots carry symbols, not colors). The POST_GATE runs the gitui tests with COLORTERM=truecolor and with it unset.
- Every 13B test that uses a real file.
- dead_code: init_for is called by init.

Drops:
- With no theme.ron, a terminal that doesn't set COLORTERM to truecolor or 24bit (including truecolor-capable tmux or ssh sessions that don't pass it) gets the classic theme instead of amber.

Tests:
  In src/ui/style.rs `mod tests`, files via NamedTempFile or a tempdir path that doesn't exist, compared with assert_theme_eq.
  - `t13c_missing_file_truecolor_is_amber`: init_for(missing, each value in edge case a) -> Theme::default().
  - `t13c_missing_file_no_truecolor_is_classic`: init_for(missing, each value in edge case b) -> Theme::classic().
  - `t13c_file_ignores_colorterm`: the two files in edge case c -> amber and Theme { tag_fg: Red, ..Theme::classic() }; "not ron" with Some("truecolor") -> Theme::classic().

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && env COLORTERM=truecolor cargo test --locked -p gitui && env -u COLORTERM cargo test --locked -p gitui && grep -q 'fn init_for' src/ui/style.rs && grep -q 'fn t13c_missing_file_truecolor_is_amber' src/ui/style.rs && grep -q 'fn t13c_missing_file_no_truecolor_is_classic' src/ui/style.rs && grep -q 'fn t13c_file_ignores_colorterm' src/ui/style.rs && grep -q 'COLORTERM' THEMES.md && grep -q 'COLORTERM' README.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 14: Theme base fixes

### STEP 14A: The Theme Base Is Read Leniently and Never Rewritten

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 14A: `base` in theme.ron is read with or without Some and ignoring case; a theme.ron that has a `base` key is never converted or rewritten as an old-format file.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
READ_ONLY_REFS:
  - src/ui/style.rs:61-162 (ThemePatchFile, into_parts), 174-270 (OldThemeFile, deserialize_some), 553-660 (apply_classic_patch, save_patch, is_truecolor, init_for, init), 845-875 (t12a_partial_old_theme_loads, t13b_bad_file_gives_classic), 1001-1131 (t13b/t13c tests, assert_theme_eq use)
  - neb: BUG-0095, BUG-0097. Decision D25
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. THEMES.md and CHANGELOG.md change in 14B, not here. The signatures of Theme::init and Theme::init_for. The missing-file COLORTERM rule (13C). save_patch's output format (it never writes a `base`). OldThemeFile must keep accepting unknown keys other than `base` (no `deny_unknown_fields`): old files with keys this fork doesn't know still convert. No test calls std::env::set_var or remove_var.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: `(base: "amber")` and `(base: Some("Amber"))` both give the amber theme; a theme.ron with any `base` key is never rewritten by gitui.

Contract & Behavior:
State changed: (1) the Theme returned by init_for for an existing file; (2) the bytes of theme.ron on disk.
Writers of (1): the patch branch (base amber / classic or absent / unknown), the old-format conversion branch, the both-failed branch (classic), the unreadable branch (classic), the missing-file branch (13C, unchanged).
Writers of (2): exactly one, save_patch, called only from the old-format conversion branch. It now runs only when the file has no top-level `base` key.

1. src/ui/style.rs, base value:
   - `base` accepts a bare string (`base: "amber"`) and `Some("...")` with the same meaning; `base: None` and a missing key mean no base.
   - The name is compared trimmed and ASCII case-insensitively: "amber" -> Theme::default() with the patch applied; "classic" -> the classic patch rules (apply_classic_patch, thumb follows selection_bg when unset); anything else (including "") -> the existing unknown-base warning, naming the value as written, and the classic patch rules.
2. src/ui/style.rs, old-format guard:
   - When the patch parse fails and the file's top-level struct has a `base` key (any value, any type), the file is not old-format: log the existing `theme error [{path:?}]: {patch_err}` line, return Theme::classic(), and leave the file byte-identical.
   - "Top-level key" means a field of the outer `( ... )` struct. The text "base" inside a value (e.g. `syntax: "base16-eighties.dark"`, `line_break: "base"`) is not a `base` key.
   - A file without a `base` key that fails the patch parse keeps today's behavior: old-format conversion (and rewrite) if it parses as OldThemeFile, else the error line and classic.
   Edge cases:
   a. `(base: "amber")` -> Theme::default(); file unchanged.
   b. `(base: "amber", selection_bg: Some("Black"))` -> Theme { selection_bg: Black, ..Theme::default() }; file unchanged.
   c. `(base: Some("Amber"))`, `(base: Some(" AMBER "))`, `(base: "Amber")` -> Theme::default().
   d. `(base: Some("CLASSIC"), tag_fg: Some("Red"))` -> Theme { tag_fg: Red, ..Theme::classic() }.
   e. `(base: "neon")` -> warning, Theme::classic().
   f. `(base: None)` -> Theme::classic().
   g. `(base: "amber", selection_bg: "Black")` (bare color fails the patch parse), `(base: 5)`, `(base: Some(5), selection_bg: "Black")` -> Theme::classic(); each file byte-identical.
   h. `(selection_bg: "Black", syntax: "base16-ocean.dark", line_break: "base")` (old format, "base" only inside values) -> converted: Theme { selection_bg: Black, scroll_thumb_fg: Black, syntax: "base16-ocean.dark", line_break: "base", ..Theme::classic() }; the file is rewritten, and a second init_for on it gives the same theme.
   i. Existing file results ignore colorterm (13C): every case above gives the same theme with Some("truecolor") and with None.

Must still work:
- Every t12*, t13b_* and t13c_* test and test_smoke, unchanged: base-less patches fill from classic, `Some("amber")`/`Some("classic")`/`Some("neon")` as in 13B, old-format conversion (t12a_partial_old_theme_loads, t12c_panel_bg_default_patch_and_old_format), "not ron" left unchanged (t13b_bad_file_gives_classic).
- Theme::init callers (src/main.rs, src/gitui.rs, scrollbar.rs and diff.rs tests) compile unchanged.
- dead_code is denied crate-wide: any new helper has a production caller.

Drops: none

Tests:
  In src/ui/style.rs `mod tests`, files via NamedTempFile, loaded with Theme::init_for(path, Some("truecolor")) unless the case says otherwise, compared with assert_theme_eq; "unchanged" means fs::read_to_string after the call equals the text written.
  - `t14a_bare_base_amber`: edge cases a and b -> expected themes; both files unchanged.
  - `t14a_base_ignores_case`: edge cases c, d, e, f -> expected themes.
  - `t14a_base_file_never_rewritten`: the three files in edge case g, with Some("truecolor") and with None -> Theme::classic() each time; every file unchanged.
  - `t14a_old_format_with_base_text_converts`: edge case h -> expected theme; file text differs from what was written; second init_for gives the same theme.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t14a_bare_base_amber' src/ui/style.rs && grep -q 'fn t14a_base_ignores_case' src/ui/style.rs && grep -q 'fn t14a_base_file_never_rewritten' src/ui/style.rs && grep -q 'fn t14a_old_format_with_base_text_converts' src/ui/style.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 14B: Base-Less Theme Files Say How to Get Amber

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 14B: loading a theme.ron without a base logs one info line naming base: Some("amber"); THEMES.md leads with the classic-fill rule and the base rules from 14A; CHANGELOG Unreleased records the change.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - THEMES.md
  - CHANGELOG.md
READ_ONLY_REFS:
  - src/ui/style.rs:590-660 (init_for after 14A)
  - THEMES.md:1-80, CHANGELOG.md:8-22
  - neb: TASK-0137, BUG-0096. Decision D26
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. The theme init_for returns for every file (14A and 13C results are unchanged). The notice never writes to theme.ron. No new log line for the missing-file, unreadable, parse-error or old-format-conversion branches. No other CHANGELOG section or release changes. README.md doesn't change.

[PRE_GATE]
grep -q 'fn t14a_bare_base_amber' src/ui/style.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a truecolor user whose partial theme.ron flipped to classic in 13B can find out why, and how to get amber back, from the log or the docs.

Contract & Behavior:
State changed: none (one log line; two docs). Writers of theme.ron stay exactly as 14A left them.

1. src/ui/style.rs, in init_for: when the file is read, parses as a patch, and has no base (`base` key missing or `base: None`), log at info level exactly:
   `theme {theme_path:?} has no base; unset fields use the classic colors. Add base: Some("amber") to use the amber theme.`
   Once per init_for call, whatever colorterm says.
   Edge cases (which states log it):
   a. `(tag_fg: Some("Red"))`, `()`, `(base: None)`: logs the line.
   b. `base` set to any value, known or unknown, bare or Some: no notice (an unknown base keeps its existing warning).
   c. Missing file, unreadable file, patch-and-old-format parse failure, a file rejected by the 14A base guard: no notice.
   d. Old-format conversion: no notice on the run that converts (it logs the existing conversion line); the converted, base-less file logs the notice on later loads like case a.
   Testing note: the log line is not asserted by a test. `log` allows one process-wide logger and test_smoke already installs env_logger, so a capturing test logger would race it. POST_GATE greps the literal; Hydrogen checks in the diff that it sits only on the case-a branch.
2. THEMES.md, Configuration section (line 10): the paragraph opens with: To change colors, add a `theme.ron` file with the fields you want to override. Unset fields are filled from the classic gitui colors unless the file sets `base: Some("amber")`. The current first sentence of that paragraph (the one BUG-0096 names) is removed. The paragraph also says: base names ignore case, `base: "amber"` works without `Some`, and a file that has a `base` key but doesn't parse falls back to classic and is left unchanged. Keep the rest of the paragraph's rules (old-format conversion, classic fallback on a bad file). The line-77 note ("wrap values in `Some`") says `base` is the one field that also takes a bare string.
3. CHANGELOG.md, `## Unreleased` -> `### Changed`, appended as the last bullet:
   `* a `theme.ron` without `base` now fills unset fields from the classic colors instead of amber; add `base: Some("amber")` to keep the amber theme`

Must still work:
- All 14A, 13B and 13C theme tests, unchanged.
- The unknown-base warning and the `theme error` line keep their text.
- THEMES.md line 6 (COLORTERM default rule), the palette table and both ron examples stay.

Drops: none

Tests:
  In src/ui/style.rs `mod tests`, files via NamedTempFile, compared with assert_theme_eq.
  - `t14b_baseless_file_untouched`: the three files in edge case a with Theme::init_for(path, Some("truecolor")) -> Theme { tag_fg: Red, ..Theme::classic() }, Theme::classic(), Theme::classic(); each file's text after the call equals what was written.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t14b_baseless_file_untouched' src/ui/style.rs && grep -qF 'has no base; unset fields use the classic colors' src/ui/style.rs && grep -qF 'Unset fields are filled from the classic gitui colors unless' THEMES.md && ! grep -qF 'To change the colors of the default theme' THEMES.md && grep -qF 'without `base` now fills unset fields from the classic colors' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15A: A Base File Keeps Its Bare Colors

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15A: a theme.ron that sets base and writes its colors without Some gets those colors on the named base and is never rewritten; THEMES.md says so.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/style.rs:167-345 (deserialize_optional_string, deserialize_present, OldThemeFile, into_patch)
  - src/ui/style.rs:627-737 (apply_classic_patch, save_patch, init_for)
  - src/ui/style.rs:1293-1336 (t14a_base_file_never_rewritten, t14a_old_format_with_base_text_converts)
  - THEMES.md:8-11, 68-78
  - neb: BUG-0098. Decision D28
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Patch-format files (colors in Some) resolve exactly as today. The old-format conversion of a file without a base key (rewrite + "Converted old theme" log) is unchanged. No new log lines; the unknown-base warning and the `theme error` line keep their text. Theme fields and their defaults don't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: a user who writes `(base: "amber", selection_bg: "Black")`, the bare form THEMES.md shows for base, gets amber with a black selection instead of a plain classic theme.

Contract & Behavior:
State changed: the Theme returned by Theme::init_for for a file that fails the patch parse but parses in the old (bare-color) format and has a `base` key. Writers of theme.ron: only save_patch, still called only for an old-format file with no `base` key. No file that has a `base` key is ever written.

1. src/ui/style.rs, init_for, old-format branch: when the file has a `base` key, read its value with the same rules as the patch format (bare string, Some(string) or None; name trimmed and matched ASCII case-insensitively) and resolve the bare colors on it exactly as the patch branch does: "amber" -> Theme::default() plus the colors; "classic" -> the classic patch rule (apply_classic_patch, so an unset scroll_thumb_fg follows selection_bg); an unknown name -> the existing unknown-base warning and the classic patch rule; None -> the classic patch rule. The file is never rewritten. A `base` value that isn't a string, Some(string) or None still rejects the whole file: `theme error` log, Theme::classic(), file unchanged.
   Edge cases (which wins):
   a. `(base: "amber", selection_bg: "Black")` and `(base: Some("amber"), selection_bg: "Black")`: Theme { selection_bg: Black, ..Theme::default() }; file unchanged.
   b. `(base: " AMBER ", tag_fg: "Red")`: Theme { tag_fg: Red, ..Theme::default() }.
   c. `(base: "classic", selection_bg: "Black")`: Theme { selection_bg: Black, scroll_thumb_fg: Black, ..Theme::classic() }; file unchanged.
   d. `(base: "neon", tag_fg: "Red")`: Theme { tag_fg: Red, ..Theme::classic() }; unknown-base warning; file unchanged.
   e. `(base: None, tag_fg: "Red")`: Theme { tag_fg: Red, ..Theme::classic() }; file unchanged.
   f. `(base: 5)` and `(base: Some(5), selection_bg: "Black")`: Theme::classic(); file unchanged (as today).
   g. Old-format file without `base`, e.g. `(selection_bg: "Black", syntax: "base16-ocean.dark", line_break: "base")`: converted and rewritten exactly as today.
   h. COLORTERM never changes the result for any of a-f (an existing file ignores it, 13C).
2. THEMES.md, Configuration paragraph (line 10): the parenthetical clause about a file with a base key that fails to parse is removed (such a file now loads, item 1), and the paragraph gains this sentence: A file that sets `base` is never rewritten, and it may write every color without `Some`.
   The line-77 note becomes: Note that you need to wrap values in `Some` due to the way the overrides work (as of 0.23); `base` also takes a bare string, and a file that sets `base` may write every color without `Some`.

Must still work:
- Every t13b_*, t13c_*, t14a_* and t14b_* test, except that t14a_base_file_never_rewritten loses its first case (it moves to t15a_mixed_base_keeps_colors with the new expected theme).
- The rest of THEMES.md line 10 (classic fill rule, base names ignore case, old-format conversion, classic fallback on an unreadable or unparsable file), line 6, the palette table and both ron examples.

Drops:
  - A theme.ron that sets base and writes bare colors no longer loads as plain classic with every color dropped; it gets its colors on the named base (D28).

Tests:
  In src/ui/style.rs `mod tests`, files via NamedTempFile, compared with assert_theme_eq, each with Theme::init_for(path, Some("truecolor")) and with None.
  - `t15a_mixed_base_keeps_colors`: edge cases a-e -> the expected themes; each file's text after the call equals what was written.
  - `t14a_base_file_never_rewritten`: the two files in edge case f -> Theme::classic(); file unchanged.
  - `t14a_old_format_with_base_text_converts`: unchanged (edge case g).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t15a_mixed_base_keeps_colors' src/ui/style.rs && grep -q 'fn t14a_base_file_never_rewritten' src/ui/style.rs && grep -qF 'A file that sets `base` is never rewritten, and it may write every color without `Some`.' THEMES.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15B: The Base-Less Notice Is Tested

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15B: theme loading returns the base-less notice alongside the theme, init_for logs exactly that notice, and a test proves which files get it.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
READ_ONLY_REFS:
  - src/ui/style.rs:664-742 (init_for, init)
  - neb: TASK-0140. Decision D29
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Theme::init and Theme::init_for keep their signatures and return the same Theme for every file. The notice text doesn't change. No capturing logger, no change to test_smoke's env_logger setup. No UI notice. theme.ron writers are unchanged.

[PRE_GATE]
grep -q 'fn t15a_mixed_base_keeps_colors' src/ui/style.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: deleting or misplacing the base-less notice fails a test.

Contract & Behavior:
State changed: none at runtime (same theme, same log line). The decision to log moves into a testable function.

1. src/ui/style.rs: a private `fn load_with_notice(theme_path: &Path, colorterm: Option<&str>) -> (Self, Option<String>)` holds all of init_for's resolution. The Option is Some exactly when the base-less info line applies, holding exactly:
   `theme {theme_path:?} has no base; unset fields use the classic colors. Add base: Some("amber") to use the amber theme.`
   init_for calls it, logs the notice at info level when it's Some, and returns the theme. Every other log line stays where it is and keeps its text.
   Edge cases (which states get the notice):
   a. Notice: `(tag_fg: Some("Red"))`, `()`, `(base: None)` (patch format), and `(base: None, tag_fg: "Red")` (bare colors, 15A).
   b. No notice: `(base: "amber")`, `(base: Some("classic"))`, `(base: "neon")` (keeps its warning), `(base: "amber", selection_bg: "Black")`.
   c. No notice: missing file, unreadable path (a directory), `not ron`, `(base: 5)`.
   d. No notice: an old-format file without base, e.g. `(selection_bg: "Black")`, on the run that converts it (as 14B case d).
   e. colorterm Some("truecolor") and None give the same notice.
   Testing note: the log call itself stays untested (one process-wide logger; test_smoke installs env_logger). Hydrogen checks in the diff that init_for logs the returned notice and nothing else.

Must still work:
- Every theme test in src/ui/style.rs, unchanged.
- init_for returns the theme load_with_notice returns, for every file.

Drops: none

Tests:
  In src/ui/style.rs `mod tests`, files via NamedTempFile (a tempdir for the unreadable case, a path inside an empty tempdir for missing), each with Some("truecolor") and None.
  - `t15b_notice_only_without_base`: edge case a files -> notice equal to the format above with that path; edge cases b, c, d -> None; the theme half equals Theme::init_for's result for the same file and colorterm.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn load_with_notice' src/ui/style.rs && grep -q 'fn t15b_notice_only_without_base' src/ui/style.rs && grep -qF 'has no base; unset fields use the classic colors' src/ui/style.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15C: The Changelog Names the Amber Default

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15C: the CHANGELOG Unreleased theme line describes the change users will see, amber on truecolor terminals with no theme.ron, instead of an unreleased intermediate state.

[SCOPE_LOCK]
ALLOWED_FILES:
  - CHANGELOG.md
READ_ONLY_REFS:
  - CHANGELOG.md:8-24
  - THEMES.md:1-11
  - neb: BUG-0099
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No other CHANGELOG line, section or release changes. README.md and THEMES.md don't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: someone upgrading from released gitui reads what actually changed for them.

Contract & Behavior:
State changed: one CHANGELOG line.

1. CHANGELOG.md, `## Unreleased` -> `### Changed`: the bullet that starts `* a `theme.ron` without `base` now fills unset fields` is replaced, in the same position, by exactly:
   `* amber-on-black default theme when there is no `theme.ron` and `COLORTERM` is `truecolor` or `24bit`; an existing `theme.ron` keeps the classic colors unless it sets `base: Some("amber")` ([THEMES.md](THEMES.md))`
   Edge cases:
   a. The four other `### Changed` bullets, the `### Added` and `### Fixes` sections keep their text and order.
   b. Exactly one Unreleased bullet mentions amber.

Must still work:
- Everything in CHANGELOG.md outside that one bullet.

Drops:
  - The CHANGELOG line saying a base-less theme.ron now fills from classic "instead of amber" (released gitui never had amber; BUG-0099).

Tests:
  - none (docs only); POST_GATE greps the new line and the absence of the old one.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qF '* amber-on-black default theme when there is no `theme.ron` and `COLORTERM` is `truecolor` or `24bit`' CHANGELOG.md && ! grep -qF 'from the classic colors instead of amber' CHANGELOG.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15D: The Frame Is Painted With the Canvas Color

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15D: a new canvas_bg theme field (amber #000000, classic Reset) paints the whole frame before anything else draws.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - src/app.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/style.rs:17-165 (palette consts, Theme, ThemePatchFile, into_parts)
  - src/ui/style.rs:246-380 (OldThemeFile, into_patch, classic)
  - src/ui/style.rs:627-650, 745-781, 822-887 (apply_classic_patch, save_patch, Default, assert_theme_eq)
  - src/app.rs:258-303 (App::draw), 1513-1535 (make_test_app), 3200-3214 (render_app)
  - THEMES.md:12-47
  - neb: FEAT-0004 (P3-04)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. No other Theme field or default changes. Classic renders exactly as today. The insta snapshots in src/snapshots/ don't change. Widgets that set their own bg (including an explicit Color::Reset, e.g. Theme::tags(false)) aren't changed here; that is the Phase 16 pane migration.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: on the amber theme, every cell no widget paints is black, not the terminal's own background.

Contract & Behavior:
State changed: a new Theme field `canvas_bg: Color`. Writers: Theme::default (amber) = Color::Rgb(0, 0, 0) via a `BG_BLACK` const; Theme::classic = Color::Reset; the patch file key `canvas_bg: Some(<color>)`; the old-format key `canvas_bg: <color>`; save_patch through the existing patch diff. assert_theme_eq compares it.

1. src/ui/style.rs: the field as above, read from patch and old-format files like every other color; `pub fn canvas(&self) -> Style` = Style::default().bg(canvas_bg).
2. src/app.rs, App::draw: first paints the whole frame area with Theme::canvas(), then draws everything as today.
3. THEMES.md, Default Theme table: a row `| `canvas_bg` | `#000000` |` directly above the `syntax` row.
   Edge cases:
   a. Amber, 80x24 and 18x12: cell (0, 0) and cell (width - 1, 1) (outside the tab bar's 1-column margin) have bg Rgb(0, 0, 0).
   b. Classic, same sizes and cells: bg Color::Reset (unchanged look).
   c. `(canvas_bg: Some("Black"))`: Theme { canvas_bg: Black, ..Theme::classic() }.
   d. `(base: "amber", canvas_bg: Some("Red"))`: Theme { canvas_bg: Red, ..Theme::default() }.
   e. Old-format `(canvas_bg: "Black")`: converted; the theme is classic with canvas_bg Black; a second load of the rewritten file gives the same theme.
   f. Redraw after a resize paints the new area (it's painted every draw).

Must still work:
- All theme tests (assert_theme_eq now includes canvas_bg).
- The three insta snapshots (text only) unchanged.
- Every App rendering test in src/app.rs and src/gitui.rs.

Drops: none

Tests:
  - `t15d_canvas_bg_from_theme` (src/ui/style.rs `mod tests`): Theme::default().canvas_bg == Rgb(0, 0, 0); Theme::classic().canvas_bg == Reset; edge cases c, d, e via NamedTempFile and Theme::init_for(path, None).
  - `t15d_frame_painted_with_canvas` (src/app.rs tests): an App built like make_test_app with Theme::default(), drawn into TestBackend 80x24 and 18x12 -> edge case a; the same with Theme::classic() -> edge case b. A helper that takes the Theme is the coder's choice.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn canvas' src/ui/style.rs && grep -q 'fn t15d_canvas_bg_from_theme' src/ui/style.rs && grep -q 'fn t15d_frame_painted_with_canvas' src/app.rs && grep -qF '| `canvas_bg` | `#000000` |' THEMES.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15E: The Tab Bar Uses the Amber Chrome

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15E: the active tab is bold and underlined; a new rule_fg field (amber #5C3A00; classic follows disabled_fg) colors the tab dividers and the rule under the tab bar.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
  - src/app.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/style.rs:393-456 (block, title, tab, text)
  - src/ui/style.rs:627-650 (apply_classic_patch, save_patch: the scroll_thumb_fg pattern)
  - src/app.rs:1373-1441 (draw_top_bar)
  - src/popups/branchlist.rs:660-672 (the other Theme::tab caller)
  - src/strings.rs:97 (tab_divider)
  - neb: FEAT-0004 (P3-04). Decision D30
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Tab labels, divider text, tab widths and the repo-path ellipsis don't change. Inactive tabs and the repo path keep disabled_fg. src/popups/branchlist.rs isn't edited (its active tab gains BOLD through Theme::tab; its divider keeps its current style). The insta snapshots don't change.

[PRE_GATE]
true

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: the tab bar matches the Nebulous/Orrery chrome on amber, and classic looks the same apart from a bold active tab.

Contract & Behavior:
State changed: a new Theme field `rule_fg: Color`. Writers: Theme::default = AMBER_DARK; Theme::classic = Color::DarkGray; patch key `rule_fg: Some(<color>)`; old-format key `rule_fg: <color>`; apply_classic_patch: when the file doesn't set rule_fg, rule_fg = the resolved disabled_fg; the amber base has no fallback (unset stays AMBER_DARK); save_patch writes rule_fg only when it differs from disabled_fg. assert_theme_eq compares it.

1. src/ui/style.rs: the field; `pub fn rule(&self) -> Style` = fg rule_fg. Theme::tab(true) adds Modifier::BOLD and keeps fg selected_tab and UNDERLINED. Theme::tab(false) unchanged.
2. src/app.rs, draw_top_bar: the bottom border uses Theme::rule(); each divider is drawn in Theme::rule(); labels and path keep their styles.
3. THEMES.md: Default Theme table row `| `rule_fg` | `#5C3A00` |` directly above the `syntax` row (below canvas_bg if 15D landed), plus one sentence after the table: With the classic base, an unset `rule_fg` follows `disabled_fg`.
   Edge cases:
   a. Amber, 80x24: the "Status" label cells have fg Rgb(255, 216, 102) with BOLD and UNDERLINED; the "Log" label cells fg Rgb(153, 99, 0); every divider cell and every rule-row cell from x = 1 to width - 2 at y = 1 fg Rgb(92, 58, 0); the repo-path cells fg Rgb(153, 99, 0).
   b. Amber, 18x12 (labels cut off): the visible "Status" cells keep the active style; every rule-row cell from x = 1 to 16 fg Rgb(92, 58, 0).
   c. Classic, 80x24: rule-row and divider cells fg DarkGray (as today); "Status" cells fg Reset, BOLD and UNDERLINED.
   d. Classic file `(disabled_fg: Some("Red"))`: rule_fg Red. `(disabled_fg: Some("Red"), rule_fg: Some("Green"))`: Green.
   e. `(base: "amber", disabled_fg: Some("Red"))`: rule_fg Rgb(92, 58, 0).
   f. Old-format `(disabled_fg: "Red")`: converted; the rewritten file has no `rule_fg`; reload gives rule_fg Red. Old-format `(rule_fg: "Green")`: the rewritten file keeps it; reload gives Green.
   g. Switching tabs (keys 1-5) moves the active style; the rule and dividers keep rule_fg.

Must still work:
- All theme tests, the branch list's Local/Remote tabs (labels, switching), every App rendering test, the three insta snapshots.

Drops: none

Tests:
  - `t15e_rule_fg_from_theme` (src/ui/style.rs `mod tests`): edge cases d, e, f via NamedTempFile and Theme::init_for(path, None); Theme::tab(true) has BOLD and UNDERLINED for both themes.
  - `t15e_tab_bar_chrome` (src/app.rs tests): App drawn into TestBackend -> edge cases a, b (Theme::default()) and c (Theme::classic()); then the "2" key event selects Log and the "Log" cells carry the active style (edge case g).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn rule' src/ui/style.rs && grep -q 'fn t15e_rule_fg_from_theme' src/ui/style.rs && grep -q 'fn t15e_tab_bar_chrome' src/app.rs && grep -qF '| `rule_fg` | `#5C3A00` |' THEMES.md && grep -qF 'an unset `rule_fg` follows `disabled_fg`' THEMES.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 15F: The Spinner Uses the Theme

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 15F: the busy spinner at the top-left cell is drawn in the theme's selected_tab color on canvas_bg, and its blank state keeps canvas_bg.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/spinner.rs
  - src/gitui.rs
  - src/ui/style.rs
READ_ONLY_REFS:
  - src/spinner.rs:1-65
  - src/gitui.rs:34-152 (Gitui::new receives the Theme before App::new takes it; run_main_loop)
  - src/ui/style.rs canvas_bg / canvas (from 15D)
  - neb: FEAT-0004 (P3-04)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Spinner characters, position (0, 0), tick rate and when it shows don't change. No new Theme field. Classic draws exactly as today (fg and bg Reset). The insta snapshots don't change.

[PRE_GATE]
grep -q 'canvas_bg' src/ui/style.rs

[MUTATION_SPEC]
Outcome step (v2, TASK-0091 rule): each item is a required behavior with its edge cases. The implementation is the coder's choice (repo-rules, Outcome steps).

Goal: on amber the spinner is bright amber on black and never leaves a terminal-background hole at (0, 0).

Contract & Behavior:
State changed: the Style the Spinner draws its cell with. Writers: the one Spinner built in Gitui::run_main_loop, from the Theme that Gitui::new was given. The spinner still writes straight to the backend, so its blank state must carry the canvas bg: the frame draw won't repaint (0, 0) after the spinner wrote there.

1. src/ui/style.rs: `pub fn spinner(&self) -> Style` = fg selected_tab, bg canvas_bg.
2. src/spinner.rs: the spinner draws both the busy character and the blank ' ' with the Style it was given (constructor argument or draw argument: coder's choice). It still writes only when the character changes.
3. src/gitui.rs: Gitui keeps Theme::spinner() of the Theme passed to Gitui::new (taken before the Theme moves into App::new), and run_main_loop gives it to the spinner. App is not edited.
   Edge cases:
   a. Amber, active: cell (0, 0) is a SPINNER_CHARS char, fg Rgb(255, 216, 102), bg Rgb(0, 0, 0).
   b. Amber, then inactive: cell (0, 0) is ' ', bg Rgb(0, 0, 0).
   c. Classic: fg Reset, bg Reset in both states.
   d. update() while active advances the char; a draw with an unchanged char writes nothing.

Must still work:
- The main loop: spinner tick, set_state(any_work_pending), quit. Every gitui.rs test and the insta snapshots.

Drops: none

Tests:
  - `t15f_spinner_cell_styled` (src/spinner.rs tests): Terminal<TestBackend> 18x12; spinner with Theme::default().spinner(), set_state(true), draw -> edge case a read from terminal.backend().buffer(); set_state(false), draw -> edge case b; same with Theme::classic().spinner() -> edge case c.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn spinner' src/ui/style.rs && grep -q 'fn t15f_spinner_cell_styled' src/spinner.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 16: Linux CI/CD Stabilization

### STEP 16A: Exclude Tracker and Orrery Files From `tombi`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16A: Exclude `.tracker/**` and `.orrery/**` from `tombi.toml` so `tombi format --check` ignores machine-generated tracker/orchestrator TOML files while enforcing `line-width = 220` across all project TOML files.

[SCOPE_LOCK]
ALLOWED_FILES:
  - tombi.toml
READ_ONLY_REFS:
  - tombi.toml:1-5 (current `[format.rules]` with `line-width = 220` and MSRV 1.88 comment)
  - .github/workflows/ci.yml:111-119 (uses `tombi` `0.9.0` and runs `tombi format --check`)
  - Makefile:47-48 (`sort` target runs `tombi format --check`)
  - Locked Decisions (`tombi.toml`: `line-width = 220`, excluding `.tracker/**` and `.orrery/**`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not alter `.tracker/**`, `.orrery/**`, `Cargo.toml`, or `deny.toml`. Do not add unknown Tombi keys (`tombi-config::Config` rejects unknown fields).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `tombi format --check` skips `.tracker/**` and `.orrery/**` and passes on the tracked repository while preserving the `line-width = 220` rule for MSRV 1.88 Cargo compatibility.

Contract & Behavior:
  1. `tombi.toml`: add a `[files]` table before `[format.rules]` (matching Tombi v0.9.0 schema key order) setting `exclude = [".orrery/**", ".tracker/**"]`.
  2. Preserve the existing `[format.rules]` table with `line-width = 220` and its explanatory MSRV 1.88 inline-table comment.
  3. Keep the file valid TOML 1.0 with LF line endings and a trailing newline, containing only the `[files]` and `[format.rules]` tables.

Must still work:
  - `[format.rules].line-width = 220` continues to keep single-line Cargo dependency inline tables compatible with Rust 1.88.
  - All tracked project TOML files (`Cargo.toml`, member `Cargo.toml`s, `deny.toml`, `rustfmt.toml`, `rust-toolchain.toml`, `.clippy.toml`, `typos.toml`, `tombi.toml`) remain subject to `tombi format --check`.

Drops: none

Tests:
  - Config verification (`POST_GATE` `python3` `tomllib` assertion): parses `tombi.toml` -> top-level keys are exactly `{"files", "format"}`, `files.exclude` equals `{".orrery/**", ".tracker/**"}`, and `format.rules."line-width"` equals `220`.
  - Formatter verification (`POST_GATE`): runs `tombi format --check` whenever `tombi` is present on `PATH` (enforced in CI and on hosts with `tombi` installed).

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && python3 -c 'import tomllib; c = tomllib.load(open("tombi.toml", "rb")); assert set(c.keys()) == {"files", "format"}; assert set(c["files"]["exclude"]) == {".orrery/**", ".tracker/**"}; assert c["format"]["rules"]["line-width"] == 220' && { ! command -v tombi >/dev/null 2>&1 || tombi format --check; }

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 16B: Fix the Empty-Diff Focus Test Race (`BUG-0076`)

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16B: Eliminate the background `AsyncDiff` timing race in `tabs::status::tests::t7j_focus_leaves_only_loaded_empty_diff` (`BUG-0076`) so focus-retention and loaded-empty return checks pass deterministically on every run.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/tabs/status.rs
READ_ONLY_REFS:
  - src/tabs/status.rs:341-368 (`Status::switch_focus`)
  - src/tabs/status.rs:496-558 (`Status::update_diff`, `Status::request_diff`)
  - src/tabs/status.rs:1076-1138 (`drain_pending`, `t7j_focus_leaves_only_loaded_empty_diff`)
  - asyncgit/src/diff.rs:97-153 (`AsyncDiff::request` returns `Ok(None)` synchronously for a fresh `DiffParams` hash and `Ok(current.1.clone())` if the same hash was already requested and finished)
  - src/components/diff.rs:160-223, 266-273 (`DiffComponent::clear`, `update`, `is_empty`, `is_loaded_empty`)
  - neb: `BUG-0076`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change production `Status` focus or diff-loading behavior. Do not weaken assertions, sleep to hide timing, or mark `t7j_focus_leaves_only_loaded_empty_diff` as `#[ignore]`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `t7j_focus_leaves_only_loaded_empty_diff` passes 100% deterministically regardless of rayon thread scheduling, proving both that focus stays on `Focus::Diff` while a diff is pending and that focus returns to the originating pane (`Focus::Stage` or `Focus::WorkDir`) once the loaded diff is empty or the file list is cleared.

Contract & Behavior:
  1. `src/tabs/status.rs` (`mod tests`, `t7j_focus_leaves_only_loaded_empty_diff`):
     - Eliminate the race where `switch_focus(Focus::Stage|WorkDir)` triggers a background `AsyncDiff::request` for an item before `switch_focus(Focus::Diff)` requests the same `DiffParams` again (allowing the background worker to finish in between and return `Some(empty_diff)` instead of `None`).
     - Ensure that for both `Focus::Stage` and `Focus::WorkDir`, entering `Focus::Diff` issues the first `AsyncDiff::request` for a fresh item (or otherwise guarantees `request_diff` receives `None` and sets `pending = true`), so `status.is_focus_on_diff()` is deterministically `true` immediately after `switch_focus(Focus::Diff)`.
     - Verify BOTH ways an empty diff leaves `Focus::Diff`, for BOTH `Focus::Stage` and `Focus::WorkDir`:
       a. Loaded empty diff: after waiting for the background worker (`drain_pending`) and calling `status.update_diff()`, focus leaves `Focus::Diff` and returns to the originating pane (`Focus::Stage` with `status.index.focused() == true`, or `Focus::WorkDir` with `status.index_wd.focused() == true`).
       b. Cleared file list while pending: after entering `Focus::Diff` on a fresh pending item and clearing the originating list (`set_items(&[])` + `status.update_diff()`), focus leaves `Focus::Diff` and returns to the originating pane with that pane focused.
     - Drain all pending background work before the test finishes and assert `!status.anything_pending()`.
  2. `src/tabs/status.rs` (`mod tests`, `drain_pending`): ensure `drain_pending` asserts that `!status.anything_pending()` when exiting rather than silently breaking on timeout while background work is still pending.

Must still work:
  - Every other test in `src/tabs/status.rs` (`t7j_fetch_without_upstream`, `t7j_no_push_when_detached`, etc.) and all `Status` production focus/diff flows.

Drops: none

Tests:
  - `t7j_focus_leaves_only_loaded_empty_diff` (`src/tabs/status.rs` `mod tests`): drives `Status::switch_focus` and `Status::update_diff` on synthetic `StatusItem`s for both `Focus::Stage` and `Focus::WorkDir` -> deterministically keeps `Focus::Diff` while pending, returns to `Focus::Stage`/`Focus::WorkDir` (with the originating list focused) after loaded empty diff (`drain_pending` + `update_diff`) and after clearing items (`set_items(&[])` + `update_diff`), and exits with `!status.anything_pending()`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t7j_focus_leaves_only_loaded_empty_diff' src/tabs/status.rs && for i in 1 2 3 4 5 6 7 8 9 10; do cargo test --locked --bin gitui tabs::status::tests::t7j_focus_leaves_only_loaded_empty_diff -- --exact || exit 1; done

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 16C: Update `url` Lockfile Dependency Past `RUSTSEC-2026-0592`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16C: Update `url` from `2.5.4` to `>= 2.5.9` (with its minimal compatible dependencies) in `Cargo.lock` so `cargo deny check` passes on `RUSTSEC-2026-0592` with zero new ignores and MSRV `1.88` intact.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.lock
READ_ONLY_REFS:
  - deny.toml:1-73 (`multiple-versions = "deny"`, `unsound = "all"`, existing advisory ignores must not grow)
  - asyncgit/Cargo.toml:36 (`url = "2.5"`)
  - Cargo.toml:7 (`rust-version = "1.88"`)
  - Local advisory check: `url 2.5.4` fails `RUSTSEC-2026-0592` (fixed in `>= 2.5.9`; requires `form_urlencoded >= 1.2.3`, `idna >= 1.1.0`, `percent-encoding >= 2.3.2`, all MSRV <= 1.63 and `MIT OR Apache-2.0`).
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not add any ignore to `deny.toml`. Do not run a broad recursive update that introduces duplicate crate versions (such as `syn` 2.x + 3.x) or raises any crate's `rust-version` above `1.88`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `Cargo.lock` resolves a single `url` package at version `>= 2.5.9` so `cargo deny check` passes with zero advisory, ban, license, or source failures while keeping MSRV `1.88` compatibility.

Contract & Behavior:
  1. `Cargo.lock`: perform a targeted lockfile update of `url` and its direct required minimum bumps (`form_urlencoded`, `idna`, `percent-encoding`) — using `--offline` if already cached, without `--recursive` — so `url` is `>= 2.5.9` (currently `2.5.9`) and no duplicate crate versions are introduced.
  2. Every resolved package in `Cargo.lock` must continue to have `rust-version <= 1.88` (or unspecified) and pass `cargo deny --offline check` (`advisories`, `bans`, `licenses`, `sources`).

Must still work:
  - `cargo build --workspace --locked`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, and `cargo deny --offline check`.
  - MSRV `1.88` lockfile compatibility (`Cargo.lock` `version = 4`, no package with `rust-version > 1.88`).

Drops: none

Tests:
  - Lockfile & MSRV check (`POST_GATE` `python3` checks): `Cargo.lock` contains exactly one `url` entry with version `>= 2.5.9`; `cargo metadata --locked --format-version 1` reports zero packages with `rust_version > (1, 88)`.
  - Supply-chain gate (`POST_GATE`): `cargo deny --offline check` exits `0` across advisories, bans, licenses, and sources.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && cargo deny --offline check && python3 -c 'import tomllib; vs = [p["version"] for p in tomllib.load(open("Cargo.lock", "rb"))["package"] if p["name"] == "url"]; assert len(vs) == 1 and tuple(int(x) for x in vs[0].split(".")[:3]) >= (2, 5, 9), vs' && cargo metadata --locked --format-version 1 | python3 -c 'import json, sys; bad = [(p["name"], p["version"], p["rust_version"]) for p in json.load(sys.stdin)["packages"] if p.get("rust_version") and tuple(int(x) for x in (p["rust_version"].split(".") + ["0"])[:2]) > (1, 88)]; assert not bad, bad'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 16D: Align Linux `ci.yml`, `cd.yml`, and `Makefile` Parity

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16D: Align `.github/workflows/ci.yml`, `.github/workflows/cd.yml`, and `Makefile` so Linux `gnu`, `x86_64-unknown-linux-musl`, MSRV `1.88`, and `rust-toolchain.toml` (`1.99.1`) lint/release gates match consistently with `--locked` enforcement and binary smoke checks.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/workflows/ci.yml
  - .github/workflows/cd.yml
  - Makefile
READ_ONLY_REFS:
  - .github/workflows/ci.yml:1-127
  - .github/workflows/cd.yml:1-51
  - Makefile:1-60
  - rust-toolchain.toml:1-4 (`channel = "1.99.1"`)
  - Locked Decisions (Linux-first CI/CD: `ubuntu-latest`, `stable` + MSRV `1.88`, `x86_64-unknown-linux-musl`, `fmt`, `clippy`, `tombi`, `cargo-deny`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not add macOS or Windows jobs (deferred to Phase 22 per D38). Do not alter release artifact naming (`gitui-linux-x86_64.tar.gz`), tag trigger (`*`), or `rust-toolchain.toml`.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Linux CI, CD release, and local `Makefile` targets execute the same locked build, clippy, musl test, and binary smoke checks without target or toolchain mismatches.

Contract & Behavior:
  1. `.github/workflows/ci.yml`:
     - `build` job (`matrix.rust: [stable, "1.88"]`):
       - Pass `--locked` to clippy: `cargo clippy --workspace --all-targets --locked -- -D warnings`.
       - Smoke-test the release binary (`./target/release/gitui --version`) after `cargo build --release --locked`.
     - `build-linux-musl` job:
       - Build the full workspace in debug mode: `cargo build --workspace --target x86_64-unknown-linux-musl --locked` followed by `./target/x86_64-unknown-linux-musl/debug/gitui --version`.
       - Keep release build (`cargo build --release --target x86_64-unknown-linux-musl --locked`), `./target/x86_64-unknown-linux-musl/release/gitui --version`, size check, and `cargo test --workspace --target x86_64-unknown-linux-musl --locked`.
     - `linting` job:
       - Install Rust `1.99.1` via `uses: dtolnay/rust-toolchain@master` with `with: toolchain: "1.99.1"` and `components: rustfmt` (matching the `build` job's action form and `rust-toolchain.toml` without depending on a `1.99.1` action branch).
       - Keep `cargo fmt --all -- --check`, `tombi` `0.9.0` (`tombi format --check`), and `cargo-deny@0.20.2` (`cargo deny check`).
  2. `.github/workflows/cd.yml`:
     - `release` job:
       - Test the actual release target (`x86_64-unknown-linux-musl`) via `cargo test --workspace --target x86_64-unknown-linux-musl --locked` instead of testing the host `gnu` target.
       - After `make release-linux-musl`, smoke-test `./target/x86_64-unknown-linux-musl/release/gitui --version` and list `./release/gitui-linux-x86_64.tar.gz` before publishing the GitHub Release.
     - Keep `GITUI_RELEASE: 1`, `extract-release-notes@v2`, `softprops/action-gh-release@v2`, and `./release/*.tar.gz`.
  3. `Makefile`:
     - `build-linux-musl-debug`: update to `cargo build --workspace --target=x86_64-unknown-linux-musl --locked`.
     - `clippy`: update to `cargo clippy --workspace --all-targets --locked -- -D warnings`.
     - Preserve tab indentation for all recipe lines and keep all existing `.PHONY` targets intact.
  4. Valid 2-space YAML in both workflow files with LF line endings and trailing newlines.

Must still work:
  - `make fmt`, `make clippy`, `make test`, `make deny`, `make build-release`, `make release-linux-musl`, `make test-linux-musl`, and `make sort`.
  - GitHub Actions matrix triggers (`push`/`pull_request` on `master` in `ci.yml`, `push.tags: ["*"]` in `cd.yml`) and `Swatinem/rust-cache@v2` keys.

Drops: none

Tests:
  - YAML & Makefile static validation (`POST_GATE`): parses `.github/workflows/ci.yml` and `.github/workflows/cd.yml` via `PyYAML` (guarded for container environments without PyYAML), verifies `make -n clippy build-linux-musl-debug release-linux-musl test-linux-musl` succeeds cleanly, and checks exact locked/musl/toolchain commands in all three files.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && { ! python3 -c 'import yaml' 2>/dev/null || python3 -c 'import yaml; [yaml.safe_load(open(f)) for f in (".github/workflows/ci.yml", ".github/workflows/cd.yml")]'; } && make -n clippy build-linux-musl-debug release-linux-musl test-linux-musl >/dev/null && grep -qF 'cargo clippy --workspace --all-targets --locked -- -D warnings' .github/workflows/ci.yml && grep -qF './target/release/gitui --version' .github/workflows/ci.yml && grep -qF 'cargo build --workspace --target x86_64-unknown-linux-musl --locked' .github/workflows/ci.yml && grep -qF 'toolchain: "1.99.1"' .github/workflows/ci.yml && grep -qF 'cargo test --workspace --target x86_64-unknown-linux-musl --locked' .github/workflows/cd.yml && grep -qF './target/x86_64-unknown-linux-musl/release/gitui --version' .github/workflows/cd.yml && grep -qF 'cargo build --workspace --target=x86_64-unknown-linux-musl --locked' Makefile && grep -qF 'cargo clippy --workspace --all-targets --locked -- -D warnings' Makefile

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 16E: Remove Upstream `.github` Leftovers

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 16E: Delete upstream-only `.github/FUNDING.yml` and `.github/stale.yml` so the fork repository carries no upstream sponsorship links or stale-issue automation.

[SCOPE_LOCK]
ALLOWED_FILES:
  - .github/FUNDING.yml
  - .github/stale.yml
READ_ONLY_REFS:
  - .github/FUNDING.yml:1 (`github: extrawurst`)
  - .github/stale.yml:1-18 (upstream stale-issue bot configuration)
  - Locked Decisions (`Upstream-only workflows (nightly.yml, brew.yml, FUNDING.yml, stale.yml) stay removed.`)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep `.github/dependabot.yml`, `.github/ISSUE_TEMPLATE/`, `.github/PULL_REQUEST_TEMPLATE.md`, and `.github/workflows/{ci,cd}.yml` untouched.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `.github/FUNDING.yml` and `.github/stale.yml` are removed from the repository tree.

Contract & Behavior:
  1. Delete `.github/FUNDING.yml`.
  2. Delete `.github/stale.yml`.

Must still work:
  - `.github/dependabot.yml`, `.github/workflows/ci.yml`, `.github/workflows/cd.yml`, `.github/ISSUE_TEMPLATE/`, and `.github/PULL_REQUEST_TEMPLATE.md` remain intact.

Drops: upstream GitHub sponsor config (`.github/FUNDING.yml` pointing to `extrawurst`) and upstream stale-issue bot config (`.github/stale.yml`) (locked in D35 / Locked Decisions).

Tests:
  - File removal check (`POST_GATE`): `test ! -e .github/FUNDING.yml && test ! -e .github/stale.yml` confirms both files are deleted while the workspace base gate remains green.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && test ! -e .github/FUNDING.yml && test ! -e .github/stale.yml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 17: Application security hardening

### STEP 17A: Trusted Global-Only Git Config Reader

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 17A: Export `get_global_config_string` from `asyncgit::sync` backed by `git2::Config::open_default()` so security-sensitive callers can read trusted user/system git config without trusting repo-local `.git/config`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/config.rs
  - asyncgit/src/sync/mod.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/config.rs:110-167 (`get_config_string`, `get_config_string_repo`, `test_get_config`)
  - asyncgit/src/sync/mod.rs:1-5, 64-67 (`#![deny(clippy::expect_used)]`, `pub use config::{...}`)
  - neb: `FEAT-0001`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `get_config_string` or `get_config_string_repo` behavior for existing callers. Do not mutate process-wide environment variables (`HOME`, `XDG_CONFIG_HOME`) in tests without serial isolation; prefer isolated config files or repo-local negative assertions.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `asyncgit::sync::get_global_config_string(key: &str) -> Result<Option<String>>` reads only the default global/XDG/system git configuration (`git2::Config::open_default()`) and never returns values defined only in a repository's local `.git/config`.

Contract & Behavior:
  1. `asyncgit/src/sync/config.rs`:
     - Add `pub fn get_global_config_string(key: &str) -> Result<Option<String>>` using `git2::Config::open_default()?`.
     - Share the entry-lookup logic between `get_config_string_repo` and `get_global_config_string` through a private helper taking `(&git2::Config, &str) -> Result<Option<String>>` so both return `Ok(None)` when the key is missing or has no value, `Ok(Some(value))` when present and valid UTF-8, and `Err(...)` only on genuine config-open errors.
     - Preserve `scope_time!` tracing parity if appropriate; do not use `.unwrap()` or `.expect()` in production code (`#![deny(clippy::expect_used)]` applies to `asyncgit::sync`).
  2. `asyncgit/src/sync/mod.rs`:
     - Re-export `get_global_config_string` alongside `get_config_string` in `pub use config::{ ... };`.

Must still work:
  - `get_config_string`, `get_config_string_repo`, `untracked_files_config`, `push_default_strategy_config_repo`, and existing `test_get_config`.

Drops: none

Tests:
  - `t17a_global_config_ignores_repo_local` (`asyncgit/src/sync/config.rs` `mod tests`): initializes a temporary repo (`repo_init()`), writes a unique key `"gitui.t17a.localonly" = "evil-editor"` into `repo.config()` (`.git/config`), and calls both `get_config_string(&rpath, "gitui.t17a.localonly")` and `crate::sync::get_global_config_string("gitui.t17a.localonly")` -> repo-scoped reader returns `Ok(Some("evil-editor".into()))` while global reader returns `Ok(None)`.
  - `t17a_config_reader_reads_standalone_config_file` (`asyncgit/src/sync/config.rs` `mod tests`): creates a standalone temporary git config file via `git2::Config::open(&path)`, sets `"core.editor" = "vi"`, and reads through the shared `&git2::Config` helper -> returns `Ok(Some("vi".into()))` for `"core.editor"` and `Ok(None)` for a missing key.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE 'pub fn get_global_config_string\b' asyncgit/src/sync/config.rs && grep -qE '\bget_global_config_string\b' asyncgit/src/sync/mod.rs && grep -q 'fn t17a_global_config_ignores_repo_local' asyncgit/src/sync/config.rs && grep -q 'fn t17a_config_reader_reads_standalone_config_file' asyncgit/src/sync/config.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17B: Harden External Editor Launch and Target Containment

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 17B: Harden `ExternalEditorPopup` so it never executes repo-local `core.editor` or CWD-hijacked binaries, canonicalizes and confines target files to `work_dir` or `git_dir`, and passes `--` before the target path.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/externaleditor.rs
READ_ONLY_REFS:
  - src/popups/externaleditor.rs:46-159, 232-260 (`open_file_in_editor`, `run_editor`, existing tests)
  - asyncgit/src/sync/config.rs (`get_global_config_string` from STEP 17A)
  - asyncgit/src/sync/utils.rs:91-104 (`repo_dir`, `repo_work_dir`)
  - src/app.rs:387-399 (caller passing worktree file path)
  - src/popups/commit.rs:165-226 (caller passing `<git_dir>/COMMIT_EDITMSG`)
  - src/main.rs:34-57 (`#![deny(clippy::unwrap_used, clippy::filetype_is_file, clippy::panic)]`)
  - Cargo.toml:67 (`which = "8.0"`)
  - neb: `BUG-0025`, `BUG-0026`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `ExternalEditorPopup::draw` styling (deferred to Phase 20) or break `EnterAlternateScreen` error-logging drop guard. Do not mutate process-wide `PATH` or `GIT_EDITOR` env vars in unit tests.

[PRE_GATE]
grep -qE 'pub fn get_global_config_string\b' asyncgit/src/sync/config.rs && grep -qE '\bget_global_config_string\b' asyncgit/src/sync/mod.rs

[MUTATION_SPEC]
Goal: Opening a file or `COMMIT_EDITMSG` in an external editor trusts only global/system `core.editor` and env vars (skipping empty values), cannot execute relative or CWD-hijacked binaries inside an untrusted repo, only opens regular files contained within `work_dir` or `git_dir`, and passes `--` before the canonicalized target path.

Contract & Behavior:
  1. `src/popups/externaleditor.rs` — trusted editor resolution (`BUG-0025`):
     - Replace `get_config_string(repo, "core.editor")` with `get_global_config_string("core.editor")` so repository-local `.git/config` `core.editor` is ignored.
     - Preserve fallback order: `GIT_EDITOR` -> global `core.editor` -> `VISUAL` -> `EDITOR` -> `"vi"`.
     - Ignore empty or whitespace-only values at every precedence level so `GIT_EDITOR=""` or `"   "` falls through to the next trusted source instead of failing or blocking fallback.
     - Structure editor resolution through a pure/injectable helper so tests verify precedence and empty-value fallthrough without mutating process environment variables.
  2. `src/popups/externaleditor.rs` — executable validation & sanitized `PATH` (`BUG-0025`):
     - Validate the selected editor string before spawning: reject empty/whitespace-only commands, NUL bytes (`\0`), and any executable (first token, unquoting leading single/double quotes if present) that is a relative path containing a path separator (`/` or `\`) or any `..` path component (such as `./evil`, `bin/editor`, `../vi`). Bare binary names (e.g. `vi`, `sh`, `code`) and clean absolute paths (e.g. `/usr/bin/vi`) are accepted.
     - Sanitize `PATH` into absolute-only directories (`std::env::split_paths` filtering `Path::is_absolute`, joined via `std::env::join_paths`), dropping `.`, empty segments, and relative paths. Make `PATH` sanitization injectable/testable without mutating process env vars.
     - On Unix (`run_editor`), resolve `sh` via `which::which_in("sh", Some(&sanitized_path), work_dir)` (failing closed if not found in absolute `PATH`) and pass `.env("PATH", &sanitized_path)` to the spawned `Command` so neither `sh` nor the editor resolves binaries from `work_dir`.
     - On non-Unix, also validate the parsed executable against relative separators/`..`, resolve bare commands via `which::which_in` against the sanitized absolute-only `PATH`, and pass `.env("PATH", &sanitized_path)`.
  3. `src/popups/externaleditor.rs` — target path containment & `--` option terminator (`BUG-0026`):
     - Before executing `LeaveAlternateScreen`, resolve and validate the target path through a dedicated helper taking `work_dir` (`repo_work_dir`), `git_dir` (`repo_dir`), and `path`:
       - Join relative `path` onto `work_dir`; keep absolute `path` as-is.
       - Canonicalize `work_dir`, `git_dir`, and the target path (`std::fs::canonicalize`).
       - Verify the canonicalized target is a regular file (`std::fs::metadata(&canonical_target)?.is_file()` — avoid `FileType::is_file()` because `clippy::filetype_is_file` is denied) and `canonical_target.starts_with(&canonical_work_dir) || canonical_target.starts_with(&canonical_git_dir)`.
       - Reject nonexistent targets, directories, `..` traversals escaping both roots, and symlinks inside `work_dir` or `git_dir` whose canonical target escapes both roots.
       - Allow regular files inside `work_dir`, `<git_dir>/COMMIT_EDITMSG` (including worktrees whose `git_dir` sits outside `work_dir`), and in-repo symlinks whose canonical target stays within `work_dir` or `git_dir`.
     - Pass the canonicalized target path after `--` (option terminator) in both Unix (`run_editor`: pass `"--"` then the canonicalized target path as arguments to `{editor}`) and non-Unix branches.
     - Update existing `test_run_editor_quoted_command` to reflect `--` preceding the target file argument (preserving the quoted-command coverage).

Must still work:
  - Editing regular files in `work_dir`, editing `<git_dir>/COMMIT_EDITMSG` from `CommitPopup::show_editor`, non-zero exit status returning an error (`test_run_editor_nonzero_exit_is_error`), quoted editor commands with arguments, and restoring the alternate screen via `defer!` on failure without panicking.

Drops:
  - Executing `core.editor` configured in a repository's local `.git/config` (locked in D36 / Phase 17).
  - Opening files or symlinks outside the repository's `work_dir` and `git_dir` via `ExternalEditorPopup::open_file_in_editor` (locked in D36 / Phase 17).
  - Shell-snippet `GIT_EDITOR`/`core.editor` wrappers that hardcode `$1` as the file path without handling a leading `--` option terminator now receive `--` as `$1` and the canonicalized file path as `$2` (locked in Phase 17 `BUG-0026`).

Tests:
  - `t17b_editor_selection_ignores_repo_local_and_empty_env` (`src/popups/externaleditor.rs` `mod tests`): configures repo-local `core.editor` in a temporary repo and drives the editor-selection helper with empty/whitespace `GIT_EDITOR` and varied `VISUAL`/`EDITOR`/global config inputs -> proves repo-local `core.editor` is ignored, empty values fall through, precedence is `GIT_EDITOR` -> global `core.editor` -> `VISUAL` -> `EDITOR` -> `"vi"`.
  - `t17b_editor_rejects_relative_path_and_cwd_hijack` (`src/popups/externaleditor.rs` `mod tests`, `#[cfg(unix)]`): creates an executable `fake_editor` inside a temporary `work_dir` that writes a marker if run -> proves `./fake_editor` and `../fake_editor` are rejected before spawn, and invoking bare `fake_editor` with a `PATH` containing `.` and a relative directory fails without executing `work_dir/fake_editor`.
  - `t17b_target_path_containment` (`src/popups/externaleditor.rs` `mod tests`): initializes a temporary repo with a regular file in `work_dir`, `COMMIT_EDITMSG` in `git_dir`, an external file outside the repo, a symlink inside `work_dir` pointing to the external file (on Unix), and a subdirectory -> target validator accepts `work_dir` file and `git_dir/COMMIT_EDITMSG` (returning canonical paths) and rejects external path, `..` traversal, escaping symlink, nonexistent file, and directory.
  - `t17b_run_editor_passes_option_terminator` (`src/popups/externaleditor.rs` `mod tests`, `#[cfg(unix)]`): runs `run_editor` with a command recording `$1` and `$2` and writing to `$2` -> asserts `$1 == "--"` and `$2` equals the target file path.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'get_global_config_string' src/popups/externaleditor.rs && grep -q 'fn t17b_editor_selection_ignores_repo_local_and_empty_env' src/popups/externaleditor.rs && grep -q 'fn t17b_editor_rejects_relative_path_and_cwd_hijack' src/popups/externaleditor.rs && grep -q 'fn t17b_target_path_containment' src/popups/externaleditor.rs && grep -q 'fn t17b_run_editor_passes_option_terminator' src/popups/externaleditor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17C: Safe `create_hook` Permissions Without `chmod` or Unwraps

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 17C: Replace the `chmod` subprocess and production `.unwrap()` calls in `git2_hooks::create_hook` with `std::fs` `0o700` permissions and `Result<PathBuf>` error propagation, and clean up workspace callers.

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/src/lib.rs
  - asyncgit/src/sync/hooks.rs
READ_ONLY_REFS:
  - git2-hooks/src/lib.rs:146-176 (`create_hook`, `create_hook_in_path`, and `mod tests` callers)
  - asyncgit/src/sync/hooks.rs:324-476 (`create_hook_in_path` test helper and `git2_hooks::create_hook` test callers)
  - neb: `BUG-0021`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `COMMIT_EDITMSG` handling (`hooks_commit_msg` / `hooks_prepare_commit_msg`, handled in STEP 17D) or `PrePushRef` validation (handled in STEP 17E).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `git2_hooks::create_hook` returns `Result<PathBuf>` with zero production `.unwrap()` panics and sets `0o700` permissions via `std::fs` without spawning `chmod`, and the duplicate `chmod` test helper in `asyncgit/src/sync/hooks.rs` is replaced with `std::fs` `0o700` as well.

Contract & Behavior:
  1. `git2-hooks/src/lib.rs`:
     - Change `pub fn create_hook(r: &Repository, hook: &str, hook_script: &[u8]) -> Result<PathBuf>` and internal `fn create_hook_in_path(path: &Path, hook_script: &[u8]) -> Result<()>` to propagate errors via `Result` with zero `.unwrap()` or `.expect()` calls in production code.
     - Remove the `std::process::Command::new("chmod")` subprocess completely.
     - On Unix, create/truncate the hook file with `std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o700)` and tighten existing files with `file.set_permissions(std::fs::Permissions::from_mode(0o700))?` before writing `hook_script`.
     - Update the doc comment on `create_hook` (remove the obsolete `# Panics` section) and update all `mod tests` callers of `create_hook` and `create_hook_in_path` in `git2-hooks/src/lib.rs`.
  2. `asyncgit/src/sync/hooks.rs`:
     - Update all `mod tests` callers of `git2_hooks::create_hook` for the `Result<PathBuf>` return type.
     - Replace the `chmod` subprocess in test helper `create_hook_in_path` with `std::fs::OpenOptions` + `Permissions::from_mode(0o700)` on Unix.

Must still work:
  - All existing hook tests in `git2-hooks` and `asyncgit::sync::hooks` (including bare repos, `core.hooksPath`, `other_paths`, and non-UTF-8 repo paths).

Drops:
  - `git2_hooks::create_hook` changes return type from `PathBuf` (panicking on error) to `Result<PathBuf>` (workspace callers updated; eliminates all production `.unwrap()` panics per `BUG-0021`).

Tests:
  - `t17c_create_hook_mode_0700_and_error_result` (`git2-hooks/src/lib.rs` `mod tests`, `#[cfg(unix)]`): (a) calls `create_hook(&repo, HOOK_PRE_COMMIT, ...)` -> returns `Ok(path)` with `mode & 0o777 == 0o700`; (b) pre-creates a `0o644` hook file and overwrites via `create_hook` -> tightens permissions to `0o700`; (c) sets `core.hooksPath` to a nonexistent directory -> `create_hook` returns `Err(...)` instead of panicking.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE 'pub fn create_hook\(' git2-hooks/src/lib.rs && grep -q 'from_mode(0o700)' git2-hooks/src/lib.rs && grep -q 'fn t17c_create_hook_mode_0700_and_error_result' git2-hooks/src/lib.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17D: Safe Atomic `COMMIT_EDITMSG` Handling

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 17D: Harden `<git_dir>/COMMIT_EDITMSG` creation, cleanup, and read-back in `git2-hooks` and `CommitPopup` with non-symlink checks, atomic `0o600` creation, RAII cleanup, bounded reads, and `OsStr` args for `prepare-commit-msg`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/src/lib.rs
  - git2-hooks/src/error.rs
  - src/popups/commit.rs
READ_ONLY_REFS:
  - git2-hooks/src/lib.rs:49, 178-205, 282-331 (`HOOK_COMMIT_MSG_TEMP_FILE`, `hooks_commit_msg`, `hooks_prepare_commit_msg`)
  - git2-hooks/src/hookspath.rs:141-149 (`HookPaths::run_hook_os_str`)
  - git2-hooks/src/error.rs:1-23 (`HooksError`)
  - src/popups/commit.rs:165-226, 1144-1174 (`show_editor`, `show_editor_with`, `t8j_no_verify_survives_editor`)
  - src/main.rs:34-57 (`#![deny(clippy::unwrap_used, clippy::filetype_is_file, clippy::panic)]`)
  - neb: `BUG-0020`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not add new crate dependencies (`Cargo.toml` / `Cargo.lock` must stay untouched). Do not change `commit.template` or `PrePushRef` behavior.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Creating, passing, reading back, and cleaning up `<git_dir>/COMMIT_EDITMSG` in `hooks_commit_msg`, `hooks_prepare_commit_msg`, and `CommitPopup::show_editor_with` refuses symlinks and non-regular files, creates the temp file atomically with mode `0o600`, guarantees cleanup on every exit path, caps read-back size at 1 MiB, and passes non-UTF-8 paths losslessly to `prepare-commit-msg` hooks.

Contract & Behavior:
  1. `git2-hooks/src/error.rs` and `git2-hooks/src/lib.rs`:
     - Define `const MAX_COMMIT_MSG_BYTES: u64 = 1024 * 1024;` (1 MiB).
     - Add descriptive error variant(s) to `HooksError` (e.g., `InvalidTempFile` / `CommitMsgTooLarge`, or structured variants with clear messages) for symlink/non-regular `COMMIT_EDITMSG` rejection and oversized commit message read-back.
     - Both `hooks_commit_msg` and `hooks_prepare_commit_msg` must share one safe `COMMIT_EDITMSG` lifecycle:
       a. Inspect `std::fs::symlink_metadata(&temp_file)`: if present and it is a symlink or not a regular file (`m.file_type().is_symlink() || !m.is_file()`), return `Err(...)` without modifying, following, or deleting the pre-existing path. If present and a regular file, remove it first.
       b. Create `<git_dir>/COMMIT_EDITMSG` atomically with `OpenOptions::new().write(true).create_new(true)` and on Unix `.mode(0o600)`. Write `msg.as_bytes()` and close the handle before running the hook.
       c. Attach an RAII drop guard immediately after creation so `<git_dir>/COMMIT_EDITMSG` is removed when leaving scope on success, hook rejection, error, or panic.
       d. On read-back after the hook exits, re-check `std::fs::symlink_metadata(&temp_file)` (refuse if the hook replaced it with a symlink or non-regular file), read via `std::io::Read::take(MAX_COMMIT_MSG_BYTES + 1)` into a fresh buffer, fail with `Err(...)` (leaving `*msg` unchanged) if the read exceeds `MAX_COMMIT_MSG_BYTES`, and assign `*msg` only on success.
     - In `hooks_prepare_commit_msg`, stop using `temp_file.as_os_str().to_string_lossy()` and `hook.run_hook(...)`; pass `[&OsStr]` (using `temp_file.as_os_str()`, `OsStr::new(source_str)`, and optional `OsStr::new(&oid_str)`) directly to `hook.run_hook_os_str(...)` so non-UTF-8 repository paths are preserved losslessly.
  2. `src/popups/commit.rs` (`CommitPopup::show_editor_with`):
     - Define `const MAX_COMMIT_MSG_BYTES: u64 = 1024 * 1024;` (1 MiB).
     - Apply the same safe `<git_dir>/COMMIT_EDITMSG` lifecycle:
       a. Check `std::fs::symlink_metadata(&file_path)`: refuse symlinks or non-regular files (`m.file_type().is_symlink() || !m.is_file()` — avoid `FileType::is_file()` because `clippy::filetype_is_file` is denied); remove an existing regular `COMMIT_EDITMSG` first.
       b. Create atomically with `OpenOptions::new().write(true).create_new(true)` and on Unix `.mode(0o600)`.
       c. Attach an RAII cleanup guard (`scopeguard::defer!` or drop guard) immediately after creation so `COMMIT_EDITMSG` is removed even when writing, `open_editor`, read-back, or prettifying fails.
       d. After `open_editor` succeeds, re-check `std::fs::symlink_metadata(&file_path)` (refuse symlink or non-regular file), read with `Read::take(MAX_COMMIT_MSG_BYTES + 1)` rejecting sizes `> MAX_COMMIT_MSG_BYTES`, prettify, and update `self.input`.

Must still work:
  - All existing `commit-msg` and `prepare-commit-msg` hook tests (including hooks that alter `$1` and exit non-zero) and `CommitPopup::show_editor_with` (`t8j_no_verify_survives_editor`, including editors saving via in-place write or atomic rename to a regular file).

Drops: none

Tests:
  - `t17d_commit_msg_refuses_symlink_sets_0600_and_cleans_up` (`git2-hooks/src/lib.rs` `mod tests`, `#[cfg(unix)]`): (a) plants a symlink at `<git_dir>/COMMIT_EDITMSG` pointing to an outside file and invokes both `hooks_commit_msg` and `hooks_prepare_commit_msg` -> both return `Err`, outside file is untouched, and symlink remains untouched; (b) runs a hook that checks `COMMIT_EDITMSG` mode -> asserts mode is `0o600` and `COMMIT_EDITMSG` no longer exists after return (both on success and on hook error).
  - `t17d_commit_msg_bounded_read_and_non_utf8_prepare` (`git2-hooks/src/lib.rs` `mod tests`, `#[cfg(unix)]`): (a) runs a `commit-msg` hook that writes `> 1 MiB` to `$1` -> returns `Err`, keeps original `msg` unchanged, and removes `COMMIT_EDITMSG`; (b) runs a `commit-msg` hook that replaces `$1` with a symlink -> returns `Err` and keeps original `msg` unchanged; (c) on Linux (`#[cfg(target_os = "linux")]`), runs `hooks_prepare_commit_msg` in a repo path containing invalid UTF-8 bytes -> succeeds and reads back the altered message.
  - `t17d_commit_popup_editmsg_safe_lifecycle` (`src/popups/commit.rs` `mod tests`, `#[cfg(unix)]`): drives `CommitPopup::show_editor_with`: (a) rejects a pre-existing symlink at `<git_dir>/COMMIT_EDITMSG` leaving target untouched; (b) observes `0o600` mode inside `open_editor` and verifies `COMMIT_EDITMSG` is deleted when `open_editor` returns `Err`; (c) rejects when `open_editor` writes `> 1 MiB` or replaces `COMMIT_EDITMSG` with a symlink, and removes `COMMIT_EDITMSG` afterward.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'MAX_COMMIT_MSG_BYTES' git2-hooks/src/lib.rs && grep -q 'MAX_COMMIT_MSG_BYTES' src/popups/commit.rs && grep -q 'fn t17d_commit_msg_refuses_symlink_sets_0600_and_cleans_up' git2-hooks/src/lib.rs && grep -q 'fn t17d_commit_msg_bounded_read_and_non_utf8_prepare' git2-hooks/src/lib.rs && grep -q 'fn t17d_commit_popup_editmsg_safe_lifecycle' src/popups/commit.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17E: Validate `pre-push` Hook Ref Names

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 17E: Validate `local_ref` and `remote_ref` in `git2-hooks` and `asyncgit::sync::hooks` against whitespace, control characters, and invalid git ref names so crafted config or refs cannot forge extra `pre-push` stdin lines.

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/src/error.rs
  - git2-hooks/src/lib.rs
  - asyncgit/src/sync/hooks.rs
READ_ONLY_REFS:
  - git2-hooks/src/error.rs:1-23 (`HooksError`)
  - git2-hooks/src/lib.rs:61-109, 247-272 (`PrePushRef`, `hooks_pre_push`)
  - asyncgit/src/sync/hooks.rs:85-113, 198-278 (`get_remote_ref_for_push`, `hooks_pre_push`, `pre_push_branch_update`, `pre_push_tag_updates`)
  - asyncgit/src/sync/tags.rs:158 (`git2::Reference::is_valid_name`)
  - neb: `BUG-0023`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep `PrePushRef::to_line` and `PrePushRef::to_stdin` signatures intact for existing callers. Do not alter `BUG-0073` remote tag delete flow (Phase 21).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Crafted `branch.<name>.merge` values or `PrePushRef` entries containing newlines, spaces, control characters, or invalid git ref names are rejected with an error before any `pre-push` hook executes.

Contract & Behavior:
  1. `git2-hooks/src/error.rs` and `git2-hooks/src/lib.rs`:
     - Add `HooksError::InvalidRefName(String)` with a clear display message.
     - Add `PrePushRef::validate(&self) -> Result<()>` and `PrePushRef::try_to_stdin(updates: &[Self]) -> Result<String>`:
       - Validate both `self.local_ref` and `self.remote_ref`: reject empty strings, any whitespace (`char::is_whitespace`), any control character (`char::is_control`, covering `\n`, `\r`, `\0`, `\t`), and any string failing `git2::Reference::is_valid_name(name)` — with the sole git-spec exception that `self.local_ref == "(delete)"` is permitted when `self.local_oid.is_none()`.
       - `try_to_stdin` validates every entry in `updates` before assembling the stdin payload (same line format as `to_stdin`).
     - In `hooks_pre_push`, call `PrePushRef::try_to_stdin(updates)?` before executing the hook so invalid ref names return `Err(HooksError::InvalidRefName(_))` and never spawn the hook script.
  2. `asyncgit/src/sync/hooks.rs`:
     - Validate ref names in `get_remote_ref_for_push` (specifically the `branch.<name>.merge` value returned when `push.default = upstream`, as well as the default `refs/heads/{branch}`), `pre_push_branch_update`, and `pre_push_tag_updates`: reject empty strings, whitespace, control characters, or names failing `git2::Reference::is_valid_name`, returning `Err(crate::error::Error::Generic(...))`.

Must still work:
  - Valid branch pushes, branch deletes (`local_oid: None`), `push.default = upstream` with valid `branch.<name>.merge` (e.g., `refs/heads/main`), tag pushes (`refs/tags/...`), empty `updates` slice, and all existing `pre-push` tests in `git2-hooks` and `asyncgit`.

Drops: none

Tests:
  - `t17e_pre_push_rejects_injected_ref_names` (`git2-hooks/src/lib.rs` `mod tests`): installs a `pre-push` hook that creates a sentinel file if executed, then calls `hooks_pre_push` with (a) newline in `remote_ref` (`"refs/heads/main\nrefs/heads/evil"`), (b) space in `local_ref` (`"refs/heads/a b"`), (c) carriage return / NUL control characters, and (d) invalid ref (`"refs/heads/a..b"`) -> every call returns `Err(HooksError::InvalidRefName(_))` and the sentinel file is never created; also asserts `PrePushRef::new("(delete)", None, "refs/heads/old", None).validate()` is `Ok(())` while `PrePushRef::new("(delete)", Some(oid), "refs/heads/old", None).validate()` is `Err(_)`.
  - `t17e_upstream_merge_ref_injection_rejected` (`asyncgit/src/sync/hooks.rs` `mod tests`): configures a temporary repo with `push.default = upstream` and sets `branch.<name>.merge` to `"refs/heads/main\nrefs/heads/forged"` and `"refs/heads/bad ref"` -> `get_remote_ref_for_push` returns `Err(_)`; setting a valid `"refs/heads/upstream-main"` returns `Ok("refs/heads/upstream-main".into())`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'InvalidRefName' git2-hooks/src/error.rs && grep -q 'fn validate(' git2-hooks/src/lib.rs && grep -q 'fn try_to_stdin(' git2-hooks/src/lib.rs && grep -q 'fn t17e_pre_push_rejects_injected_ref_names' git2-hooks/src/lib.rs && grep -q 'fn t17e_upstream_merge_ref_injection_rejected' asyncgit/src/sync/hooks.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 17F: Validate `--theme`, `-d`, and `-w` CLI Paths

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 17F: Reject path traversal and path separators in `-t`/`--theme`, reject empty or NUL `-d`/`-w` values, and verify and canonicalize `-w`/`GIT_WORK_TREE` directories in `src/args.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/args.rs
READ_ONLY_REFS:
  - src/args.rs:28-103, 137-193, 266-315 (`CliArgs`, `process_cmdline`, `app`, existing tests)
  - src/main.rs:161-176 (`process_cmdline`, `ensure_valid_path`, `Theme::init`)
  - asyncgit/src/sync/repository.rs:14-43 (`RepoPath`)
  - neb: `BUG-0030`, `BUG-0035`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not touch `src/ui/style.rs` (Phase 19) or `open_log_file`. Do not reject symlinks inside `~/.config/gitui/` (validate the CLI filename argument, preserving dotfile symlinks). Do not touch `~/.config/gitui` or mutate process env vars in unit tests.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `-t`/`--theme` only accepts a single normal filename inside the config directory (rejecting absolute paths, separators, `.`/`..`, empty strings, and NULs), `-d`/`GIT_DIR` rejects empty or NUL strings, and `-w`/`GIT_WORK_TREE` rejects empty, NUL, nonexistent, or non-directory paths and canonicalizes valid workdirs before `RepoPath` construction.

Contract & Behavior:
  1. `src/args.rs` — `--theme` validation (`BUG-0030`):
     - Add a testable helper `resolve_theme_path(confpath: &Path, raw_theme: &str) -> Result<PathBuf>` used by `process_cmdline` (validating before `fs::create_dir_all(&confpath)` so invalid arguments fail fast).
     - Reject `raw_theme` if it is empty, contains `'\0'`, contains `'/'` or `'\\'`, or if `Path::new(raw_theme).components()` does not contain **exactly one** `std::path::Component::Normal(_)` component (rejecting `.`, `..`, absolute paths like `/etc/passwd`, nested paths like `sub/theme.ron`, and traversal like `../theme.ron`).
     - For valid single filenames (such as `"theme.ron"` or `"amber.ron"`), return `Ok(confpath.join(raw_theme))` without rejecting symlinks inside `confpath`.
  2. `src/args.rs` — `-d` and `-w` validation (`BUG-0035`):
     - Add a testable helper `resolve_repo_path(gitdir: Option<&str>, workdir: Option<&str>) -> Result<RepoPath>` used by `process_cmdline`.
     - For `gitdir`: when `None`, default to `PathBuf::from(".")`; when `Some(raw)`, reject empty strings (`raw.is_empty()`) and NUL bytes (`raw.contains('\0')`).
     - For `workdir`: when `Some(raw)`, reject empty strings (`raw.is_empty()`) and NUL bytes (`raw.contains('\0')`), verify `std::fs::metadata(&path)` succeeds and `is_dir()` is true (rejecting nonexistent paths and regular files with a clear error), canonicalize via `std::fs::canonicalize(&path)`, and return `RepoPath::Workdir { gitdir, workdir: canonical_workdir }`. When `None`, return `RepoPath::Path(gitdir)`.

Must still work:
  - Default CLI invocation (`theme.ron`, `RepoPath::Path(".")`), valid custom theme filenames (`-t custom.ron`), valid `-d <dir>`, valid `-d <gitdir> -w <workdir>` (including relative `-w` canonicalized to an absolute directory), `verify_app` clap check, and all `open_log_file` tests.

Drops:
  - Passing path separators (`/`, `\`), absolute paths, or `..` traversal in `-t`/`--theme` (now rejected; only single filenames inside the config directory are accepted, locked in D36 / Phase 17).
  - Accepting empty (`""`) or NUL-containing `-d`/`GIT_DIR` or `-w`/`GIT_WORK_TREE` values, or nonexistent/non-directory `-w` paths, before repo initialization (locked in D36 / Phase 17).

Tests:
  - `t17f_theme_rejects_traversal_and_accepts_filename` (`src/args.rs` `mod tests`): calls `resolve_theme_path` with `"theme.ron"` and `"amber.ron"` -> `Ok(confpath.join(...))`; calls it with `""`, `"."`, `".."`, `"../evil.ron"`, `"sub/theme.ron"`, `"sub\\theme.ron"`, `"/etc/passwd"`, and `"bad\0.ron"` -> all return `Err`; also parses `["gitui", "-t", "../evil.ron"]` via `app().try_get_matches_from(...)` and passes the parsed value into `resolve_theme_path` -> `Err`.
  - `t17f_repo_path_validates_gitdir_and_canonicalizes_workdir` (`src/args.rs` `mod tests`): calls `resolve_repo_path` with: (a) `(None, None)` -> `Ok(RepoPath::Path(PathBuf::from(".")))`; (b) empty and NUL strings for `gitdir` and `workdir` -> all return `Err`; (c) nonexistent path and regular file path for `workdir` -> both return `Err`; (d) real temporary directory (including via a relative or symlinked path) for `workdir` -> returns `Ok(RepoPath::Workdir { workdir, .. })` with `workdir == std::fs::canonicalize(...)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn resolve_theme_path(' src/args.rs && grep -q 'fn resolve_repo_path(' src/args.rs && grep -q 'fn t17f_theme_rejects_traversal_and_accepts_filename' src/args.rs && grep -q 'fn t17f_repo_path_validates_gitdir_and_canonicalizes_workdir' src/args.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 18: Complete Application Security & Phase 17 Review Fixes

### STEP 18A: Retry Hook Spawn on `ETXTBSY`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 18A: Retry `Command::spawn` briefly on `ErrorKind::ExecutableFileBusy` in `git2-hooks/src/hookspath.rs` so parallel hook creation and execution on Linux stop flaking with `ETXTBSY`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/src/hookspath.rs
READ_ONLY_REFS:
  - git2-hooks/src/hookspath.rs:153-274 (`HookPaths::run_hook_os_str_with_stdin`)
  - git2-hooks/src/lib.rs:12-26 (`#![forbid(unsafe_code)]`, `#![deny(clippy::all, clippy::perf, clippy::pedantic, clippy::nursery)]`)
  - neb: `BUG-0102`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify `COMMIT_EDITMSG` or `PrePushRef` code (handled in 18B/18C). Do not add crate dependencies or `unsafe` code.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Spawning a hook script in `HookPaths::run_hook_os_str_with_stdin` recovers transparently from transient Linux `ETXTBSY` (`std::io::ErrorKind::ExecutableFileBusy`) errors without duplicating command arguments or delaying non-`ETXTBSY` errors.

Contract & Behavior:
  1. `git2-hooks/src/hookspath.rs`:
     - In `HookPaths::run_hook_os_str_with_stdin`, configure `command` (`.args(args)`, `.current_dir(&self.pwd)`, `.with_no_window()`, `.stdin(...)`, `.stdout(...)`, `.stderr(...)`) once before the spawn attempt so retries never append duplicate arguments.
     - Route `command.spawn()` through a private bounded retry helper (e.g., `spawn_with_etxtbsy_retry`) that retries only when `err.kind() == std::io::ErrorKind::ExecutableFileBusy`.
     - Bound retries to a small fixed maximum with short sleeps (e.g., up to 10 retries with 5–10 ms backoff per retry, total wait well under 250 ms) so persistent `ExecutableFileBusy` fails promptly instead of hanging.
     - Return `Ok(child)` immediately on success and return `Err(err)` immediately on the first attempt for every other `std::io::ErrorKind` (preserving the existing `ENOEXEC` shell fallback in `run_hook_os_str_with_stdin`).

Must still work:
  - Direct hook execution, `ENOEXEC` fallback to `sh_command().arg("--").arg(&hook)`, stdin piping (including hooks that close stdin early), signal termination (`HooksError::NoExitCode`), non-UTF-8 paths, and all existing `git2-hooks` and `asyncgit::sync::hooks` tests.

Drops: none

Tests:
  - `t18a_spawn_retries_on_executable_file_busy` (`git2-hooks/src/hookspath.rs` `mod test`): invokes the private spawn retry helper with (a) a closure returning `ErrorKind::ExecutableFileBusy` twice then `Ok(42)` -> returns `Ok(42)` after 3 calls; (b) a closure returning `ErrorKind::NotFound` -> returns `Err(NotFound)` after exactly 1 call; (c) a closure always returning `ErrorKind::ExecutableFileBusy` -> stops at the bounded retry limit and returns `Err(ExecutableFileBusy)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'ExecutableFileBusy' git2-hooks/src/hookspath.rs && grep -q 'fn t18a_spawn_retries_on_executable_file_busy' git2-hooks/src/hookspath.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 18B: Safe Atomic `COMMIT_EDITMSG` Handling

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 18B: Harden `<git_dir>/COMMIT_EDITMSG` creation, cleanup, and read-back in `git2-hooks` and `CommitPopup` with non-symlink checks, atomic `0o600` creation, RAII cleanup, bounded reads, and `OsStr` args for `prepare-commit-msg` (re-queued `STEP 17D`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/src/lib.rs
  - git2-hooks/src/error.rs
  - src/popups/commit.rs
READ_ONLY_REFS:
  - git2-hooks/src/lib.rs:49, 188-215, 294-341 (`HOOK_COMMIT_MSG_TEMP_FILE`, `hooks_commit_msg`, `hooks_prepare_commit_msg`)
  - git2-hooks/src/hookspath.rs:143-149 (`HookPaths::run_hook_os_str`)
  - git2-hooks/src/error.rs:1-23 (`HooksError`)
  - src/popups/commit.rs:165-226, 1144-1174 (`show_editor`, `show_editor_with`, `t8j_no_verify_survives_editor`)
  - src/main.rs:34-57 (`#![deny(clippy::unwrap_used, clippy::filetype_is_file, clippy::panic)]`)
  - neb: `BUG-0020`, `TASK-0155`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not add new crate dependencies (`Cargo.toml` / `Cargo.lock` must stay untouched). Do not change `commit.template` or `PrePushRef` behavior.

[PRE_GATE]
grep -q 'ExecutableFileBusy' git2-hooks/src/hookspath.rs

[MUTATION_SPEC]
Goal: Creating, passing, reading back, and cleaning up `<git_dir>/COMMIT_EDITMSG` in `hooks_commit_msg`, `hooks_prepare_commit_msg`, and `CommitPopup::show_editor_with` refuses symlinks and non-regular files, creates the temp file atomically with mode `0o600`, guarantees cleanup on every exit path, caps read-back size at 1 MiB, and passes non-UTF-8 paths losslessly to `prepare-commit-msg` hooks.

Contract & Behavior:
  1. `git2-hooks/src/error.rs` and `git2-hooks/src/lib.rs`:
     - Define `const MAX_COMMIT_MSG_BYTES: u64 = 1024 * 1024;` (1 MiB).
     - Add descriptive error variant(s) to `HooksError` (e.g., `InvalidTempFile` / `CommitMsgTooLarge`, or structured variants with clear messages) for symlink/non-regular `COMMIT_EDITMSG` rejection and oversized commit message read-back.
     - Both `hooks_commit_msg` and `hooks_prepare_commit_msg` must share one safe `COMMIT_EDITMSG` lifecycle:
       a. Inspect `std::fs::symlink_metadata(&temp_file)`: if present and it is a symlink or not a regular file (`m.file_type().is_symlink() || !m.is_file()`), return `Err(...)` without modifying, following, or deleting the pre-existing path. If present and a regular file, remove it first.
       b. Create `<git_dir>/COMMIT_EDITMSG` atomically with `OpenOptions::new().write(true).create_new(true)` and on Unix `.mode(0o600)`. Write `msg.as_bytes()` and close the handle before running the hook.
       c. Attach an RAII drop guard immediately after creation so `<git_dir>/COMMIT_EDITMSG` is removed when leaving scope on success, hook rejection, error, or panic.
       d. On read-back after the hook exits, re-check `std::fs::symlink_metadata(&temp_file)` (refuse if the hook replaced it with a symlink or non-regular file), read via `std::io::Read::take(MAX_COMMIT_MSG_BYTES + 1)` into a fresh buffer, fail with `Err(...)` (leaving `*msg` unchanged) if the read exceeds `MAX_COMMIT_MSG_BYTES`, and assign `*msg` only on success.
     - In `hooks_prepare_commit_msg`, stop using `temp_file.as_os_str().to_string_lossy()` and `hook.run_hook(...)`; pass `[&OsStr]` (using `temp_file.as_os_str()`, `OsStr::new(source_str)`, and optional `OsStr::new(&oid_str)`) directly to `hook.run_hook_os_str(...)` so non-UTF-8 repository paths are preserved losslessly.
  2. `src/popups/commit.rs` (`CommitPopup::show_editor_with`):
     - Define `const MAX_COMMIT_MSG_BYTES: u64 = 1024 * 1024;` (1 MiB).
     - Apply the same safe `<git_dir>/COMMIT_EDITMSG` lifecycle:
       a. Check `std::fs::symlink_metadata(&file_path)`: refuse symlinks or non-regular files (`m.file_type().is_symlink() || !m.is_file()` — avoid `FileType::is_file()` because `clippy::filetype_is_file` is denied); remove an existing regular `COMMIT_EDITMSG` first.
       b. Create atomically with `OpenOptions::new().write(true).create_new(true)` and on Unix `.mode(0o600)`.
       c. Attach an RAII cleanup guard (`scopeguard::defer!` or drop guard) immediately after creation so `COMMIT_EDITMSG` is removed even when writing, `open_editor`, read-back, or prettifying fails.
       d. After `open_editor` succeeds, re-check `std::fs::symlink_metadata(&file_path)` (refuse symlink or non-regular file), read with `Read::take(MAX_COMMIT_MSG_BYTES + 1)` rejecting sizes `> MAX_COMMIT_MSG_BYTES`, prettify, and update `self.input`.

Must still work:
  - All existing `commit-msg` and `prepare-commit-msg` hook tests (including hooks that alter `$1` and exit non-zero) and `CommitPopup::show_editor_with` (`t8j_no_verify_survives_editor`, including editors saving via in-place write or atomic rename to a regular file).

Drops: none

Tests:
  - `t18b_commit_msg_refuses_symlink_sets_0600_and_cleans_up` (`git2-hooks/src/lib.rs` `mod tests`, `#[cfg(unix)]`): (a) plants a symlink at `<git_dir>/COMMIT_EDITMSG` pointing to an outside file and invokes both `hooks_commit_msg` and `hooks_prepare_commit_msg` -> both return `Err`, outside file is untouched, and symlink remains untouched; (b) runs a hook that checks `COMMIT_EDITMSG` mode -> asserts mode is `0o600` and `COMMIT_EDITMSG` no longer exists after return (both on success and on hook error).
  - `t18b_commit_msg_bounded_read_and_non_utf8_prepare` (`git2-hooks/src/lib.rs` `mod tests`, `#[cfg(unix)]`): (a) runs a `commit-msg` hook that writes `> 1 MiB` to `$1` -> returns `Err`, keeps original `msg` unchanged, and removes `COMMIT_EDITMSG`; (b) runs a `commit-msg` hook that replaces `$1` with a symlink -> returns `Err` and keeps original `msg` unchanged; (c) on Linux (`#[cfg(target_os = "linux")]`), runs `hooks_prepare_commit_msg` in a repo path containing invalid UTF-8 bytes -> succeeds and reads back the altered message.
  - `t18b_commit_popup_editmsg_safe_lifecycle` (`src/popups/commit.rs` `mod tests`, `#[cfg(unix)]`): drives `CommitPopup::show_editor_with`: (a) rejects a pre-existing symlink at `<git_dir>/COMMIT_EDITMSG` leaving target untouched; (b) observes `0o600` mode inside `open_editor` and verifies `COMMIT_EDITMSG` is deleted when `open_editor` returns `Err`; (c) rejects when `open_editor` writes `> 1 MiB` or replaces `COMMIT_EDITMSG` with a symlink, and removes `COMMIT_EDITMSG` afterward.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'MAX_COMMIT_MSG_BYTES' git2-hooks/src/lib.rs && grep -q 'MAX_COMMIT_MSG_BYTES' src/popups/commit.rs && grep -q 'fn t18b_commit_msg_refuses_symlink_sets_0600_and_cleans_up' git2-hooks/src/lib.rs && grep -q 'fn t18b_commit_msg_bounded_read_and_non_utf8_prepare' git2-hooks/src/lib.rs && grep -q 'fn t18b_commit_popup_editmsg_safe_lifecycle' src/popups/commit.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 18C: Validate `pre-push` Hook Ref Names

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 18C: Validate `local_ref` and `remote_ref` in `git2-hooks` and `asyncgit::sync::hooks` against whitespace, control characters, and invalid git ref names so crafted config or refs cannot forge extra `pre-push` stdin lines (re-queued `STEP 17E`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/src/error.rs
  - git2-hooks/src/lib.rs
  - asyncgit/src/sync/hooks.rs
READ_ONLY_REFS:
  - git2-hooks/src/error.rs:1-23 (`HooksError`)
  - git2-hooks/src/lib.rs:61-109, 257-282 (`PrePushRef`, `hooks_pre_push`)
  - asyncgit/src/sync/hooks.rs:85-113, 198-278 (`get_remote_ref_for_push`, `hooks_pre_push`, `pre_push_branch_update`, `pre_push_tag_updates`)
  - asyncgit/src/sync/tags.rs:158 (`git2::Reference::is_valid_name`)
  - neb: `BUG-0023`, `TASK-0156`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep `PrePushRef::to_line` and `PrePushRef::to_stdin` signatures intact for existing callers. Do not alter `BUG-0073` remote tag delete flow (Phase 22).

[PRE_GATE]
grep -q 'ExecutableFileBusy' git2-hooks/src/hookspath.rs

[MUTATION_SPEC]
Goal: Crafted `branch.<name>.merge` values or `PrePushRef` entries containing newlines, spaces, control characters, or invalid git ref names are rejected with an error before any `pre-push` hook executes.

Contract & Behavior:
  1. `git2-hooks/src/error.rs` and `git2-hooks/src/lib.rs`:
     - Add `HooksError::InvalidRefName(String)` with a clear display message.
     - Add `PrePushRef::validate(&self) -> Result<()>` and `PrePushRef::try_to_stdin(updates: &[Self]) -> Result<String>`:
       - Validate both `self.local_ref` and `self.remote_ref`: reject empty strings, any whitespace (`char::is_whitespace`), any control character (`char::is_control`, covering `\n`, `\r`, `\0`, `\t`), and any string failing `git2::Reference::is_valid_name(name)` — with the sole git-spec exception that `self.local_ref == "(delete)"` is permitted when `self.local_oid.is_none()`.
       - `try_to_stdin` validates every entry in `updates` before assembling the stdin payload (same line format as `to_stdin`).
     - In `hooks_pre_push`, call `PrePushRef::try_to_stdin(updates)?` before executing the hook so invalid ref names return `Err(HooksError::InvalidRefName(_))` and never spawn the hook script.
  2. `asyncgit/src/sync/hooks.rs`:
     - Validate ref names in `get_remote_ref_for_push` (specifically the `branch.<name>.merge` value returned when `push.default = upstream`, as well as the default `refs/heads/{branch}`), `pre_push_branch_update`, and `pre_push_tag_updates`: reject empty strings, whitespace, control characters, or names failing `git2::Reference::is_valid_name`, returning `Err(crate::error::Error::Generic(...))`.

Must still work:
  - Valid branch pushes, branch deletes (`local_oid: None`), `push.default = upstream` with valid `branch.<name>.merge` (e.g., `refs/heads/main`), tag pushes (`refs/tags/...`), empty `updates` slice, and all existing `pre-push` tests in `git2-hooks` and `asyncgit`.

Drops: none

Tests:
  - `t18c_pre_push_rejects_injected_ref_names` (`git2-hooks/src/lib.rs` `mod tests`): installs a `pre-push` hook that creates a sentinel file if executed, then calls `hooks_pre_push` with (a) newline in `remote_ref` (`"refs/heads/main\nrefs/heads/evil"`), (b) space in `local_ref` (`"refs/heads/a b"`), (c) carriage return / NUL control characters, and (d) invalid ref (`"refs/heads/a..b"`) -> every call returns `Err(HooksError::InvalidRefName(_))` and the sentinel file is never created; also asserts `PrePushRef::new("(delete)", None, "refs/heads/old", None).validate()` is `Ok(())` while `PrePushRef::new("(delete)", Some(oid), "refs/heads/old", None).validate()` is `Err(_)`.
  - `t18c_upstream_merge_ref_injection_rejected` (`asyncgit/src/sync/hooks.rs` `mod tests`): configures a temporary repo with `push.default = upstream` and sets `branch.<name>.merge` to `"refs/heads/main\nrefs/heads/forged"` and `"refs/heads/bad ref"` -> `get_remote_ref_for_push` returns `Err(_)`; setting a valid `"refs/heads/upstream-main"` returns `Ok("refs/heads/upstream-main".into())`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'InvalidRefName' git2-hooks/src/error.rs && grep -q 'fn validate(' git2-hooks/src/lib.rs && grep -q 'fn try_to_stdin(' git2-hooks/src/lib.rs && grep -q 'fn t18c_pre_push_rejects_injected_ref_names' git2-hooks/src/lib.rs && grep -q 'fn t18c_upstream_merge_ref_injection_rejected' asyncgit/src/sync/hooks.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 18D: Trusted Repo-Aware Global Config With `includeIf` and Positive Test

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 18D: Add repo-aware `get_trusted_config_string(repo_path, key)` preserving global/XDG/system `includeIf "gitdir:..."` while ignoring repo-local/worktree config, and add an isolated child-process positive test for `get_global_config_string`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/sync/config.rs
  - asyncgit/src/sync/mod.rs
READ_ONLY_REFS:
  - asyncgit/src/sync/config.rs:110-227 (`get_config_string`, `get_global_config_string`, `get_config_string_from_config`, existing tests)
  - asyncgit/src/sync/mod.rs:1-5, 64-67 (`#![deny(clippy::expect_used)]`, `pub use config::{...}`)
  - asyncgit/src/revlog.rs:373-411 (`test_env_variables` isolated `current_exe()` child-process test pattern)
  - neb: `BUG-0106`, `TASK-0158`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Keep `get_global_config_string(key: &str)`, `get_config_string`, and `get_config_string_repo` signatures and behaviors unchanged. Do not mutate process-wide env vars (`HOME`, `XDG_CONFIG_HOME`, `GIT_CONFIG_*`) in the parent test process.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: Callers with a repository path can read trusted user/system git config (including global/XDG/system `[includeIf "gitdir:..."]` blocks) via `asyncgit::sync::get_trusted_config_string` without trusting `.git/config` or `.git/config.worktree`, and `get_global_config_string` is positively proven to return `Ok(Some(...))` from an isolated global config.

Contract & Behavior:
  1. `asyncgit/src/sync/config.rs`:
     - Keep `pub fn get_global_config_string(key: &str) -> Result<Option<String>>` unchanged (`git2::Config::open_default()?`).
     - Add `pub fn get_trusted_config_string(repo_path: &RepoPath, key: &str) -> Result<Option<String>>`:
       - Opens the repository (`repo(repo_path)?`) and its config (`repo.config()?`) so `libgit2` evaluates `[includeIf "gitdir:..."]` directives in trusted configs against the repository path.
       - Reads `key` strictly from trusted config levels (`git2::ConfigLevel::Global`, `XDG`, `System`, `ProgramData`) in git precedence order (highest trusted level winning, including entries from files included by those trusted levels via `[include]` or `[includeIf "gitdir:..."]`).
       - Strictly ignores `Local` (`.git/config` and any files included from `.git/config`), `Worktree` (`.git/config.worktree`), and `App` levels: a repo-local setting for `key` must never be returned and must never shadow or mask a trusted global/XDG/system value.
       - Returns `Ok(None)` when `key` is absent across all trusted levels (or has no value), `Ok(Some(value))` when present and valid UTF-8, and `Err(...)` only on genuine repo/config errors.
       - No `.unwrap()` or `.expect()` in production code (`#![deny(clippy::expect_used)]`).
  2. `asyncgit/src/sync/mod.rs`:
     - Re-export `get_trusted_config_string` alongside `get_global_config_string` in `pub use config::{ ... };`.

Must still work:
  - `get_config_string`, `get_config_string_repo`, `get_global_config_string`, `untracked_files_config`, `push_default_strategy_config_repo`, and existing `test_get_config`, `t17a_global_config_ignores_repo_local`, and `t17a_config_reader_reads_standalone_config_file` tests.

Drops: none

Tests:
  - `t18d_global_config_reads_some_in_isolated_home` (`asyncgit/src/sync/config.rs` `mod tests`, `#[cfg(unix)]`): spawns a child process via `std::env::current_exe()` (`--exact`) with temporary `HOME` containing `.gitconfig` defining `gitui.t18d.globalkey = "trusted-editor"`, clean temporary `XDG_CONFIG_HOME`, `GIT_CONFIG_NOSYSTEM=1`, and `GIT_CONFIG_GLOBAL` removed -> child asserts `get_global_config_string("gitui.t18d.globalkey")` returns `Ok(Some("trusted-editor".into()))`, missing key returns `Ok(None)`, and a repo-local key in a temp repo's `.git/config` returns `Ok(None)`.
  - `t18d_trusted_config_honors_include_if_and_ignores_local` (`asyncgit/src/sync/config.rs` `mod tests`, `#[cfg(unix)]`): spawns an isolated child process with temporary `HOME/.gitconfig` setting `[gitui "t18d"] editor = "base-global"` and `[includeIf "gitdir:<canonical_match_dir>/"] path = <inc_file>` (where `<inc_file>` sets `[gitui "t18d"] editor = "include-if-editor"`), clean `XDG_CONFIG_HOME`, `GIT_CONFIG_NOSYSTEM=1`, and `GIT_CONFIG_GLOBAL` removed:
    - Repo A inside `<canonical_match_dir>/repo_a` with repo-local `gitui.t18d.editor = "evil-local"` -> `get_trusted_config_string(&repo_a_path, "gitui.t18d.editor")` returns `Ok(Some("include-if-editor".into()))` while `get_config_string(&repo_a_path, "gitui.t18d.editor")` returns `Ok(Some("evil-local".into()))`.
    - Repo B outside `<canonical_match_dir>/` with repo-local `gitui.t18d.editor = "evil-local"` and `gitui.t18d.localonly = "evil-only"` -> `get_trusted_config_string(&repo_b_path, "gitui.t18d.editor")` returns `Ok(Some("base-global".into()))` and `get_trusted_config_string(&repo_b_path, "gitui.t18d.localonly")` returns `Ok(None)`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -qE 'pub fn get_trusted_config_string\b' asyncgit/src/sync/config.rs && grep -qE '\bget_trusted_config_string\b' asyncgit/src/sync/mod.rs && grep -q 'fn t18d_global_config_reads_some_in_isolated_home' asyncgit/src/sync/config.rs && grep -q 'fn t18d_trusted_config_honors_include_if_and_ignores_local' asyncgit/src/sync/config.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

### STEP 18E: Fix External Editor `--`, `~/`/`VAR=val` Parsing, Unset `PATH`, and `includeIf` Wiring

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 18E: Drop unconditional `--` before canonicalized editor target paths, accept unquoted `~/...` and `VAR=val ...` Unix editor commands while rejecting env-prefixed relative paths, fall back to absolute system `PATH` when `PATH` is unset, and wire `get_trusted_config_string` in `src/popups/externaleditor.rs`.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/externaleditor.rs
READ_ONLY_REFS:
  - src/popups/externaleditor.rs:54-314, 387-706 (`open_file_in_editor`, `validate_editor_command`, `sanitize_path`, `run_editor_with_path`, existing tests)
  - asyncgit/src/sync/config.rs (`get_trusted_config_string` from STEP 18D)
  - src/main.rs:34-57 (`#![deny(clippy::unwrap_used, clippy::filetype_is_file, clippy::panic)]`)
  - neb: `BUG-0103`, `BUG-0104`, `BUG-0105`, `BUG-0106`
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `ExternalEditorPopup::draw` styling (deferred to Phase 21) or break `resolve_contained_target` containment or `EnterAlternateScreen` drop guard. Do not mutate process-wide env vars in unit tests.

[PRE_GATE]
grep -qE 'pub fn get_trusted_config_string\b' asyncgit/src/sync/config.rs && grep -qE '\bget_trusted_config_string\b' asyncgit/src/sync/mod.rs

[MUTATION_SPEC]
Goal: External editor launch honors global `includeIf "gitdir:..."` `core.editor`, passes canonicalized target paths directly as `$1` (restoring POSIX wrappers and non-POSIX editors while guarding relative dash-prefixed paths without `--`), accepts valid `~/...` and `VAR=val ...` commands while blocking env-prefixed relative paths, and succeeds when `PATH` is unset.

Contract & Behavior:
  1. `src/popups/externaleditor.rs` — wire repo-aware trusted config (`BUG-0106`):
     - Replace `get_global_config_string("core.editor")` in `ExternalEditorPopup::open_file_in_editor` (and `t17b_editor_selection_ignores_repo_local_and_empty_env`) with `get_trusted_config_string(repo, "core.editor")`.
  2. `src/popups/externaleditor.rs` — restore `$1` target argument without unconditional `--` (`BUG-0103`, D40):
     - Remove the unconditional `"--"` argument before the target path in both Unix (`run_editor_with_path`) and non-Unix (`open_file_in_editor`) launch branches so canonicalized target paths are passed directly as `$1` (or the sole file argument on non-Unix).
     - Guard any relative target path whose string/bytes start with `'-'` by normalizing it with a `./` prefix (e.g., `Path::new(".").join(path)`) before passing it to the editor, so a dash-prefixed relative path cannot be misinterpreted as an option flag without injecting `"--"` or shifting `$1`. Canonicalized paths from `resolve_contained_target` are always absolute and passed verbatim.
     - Restore `test_run_editor_quoted_command` to `"sh -c 'printf edited > \"$1\"' sh"`.
     - Replace `t17b_run_editor_passes_option_terminator` with `t18e_run_editor_passes_target_as_arg1_and_guards_dash_path`.
  3. `src/popups/externaleditor.rs` — shell-aware executable validation (`BUG-0104`):
     - Update command extraction and validation for Unix (`validate_editor_command`) to tokenize leading shell words respecting single and double quotes (rejecting unclosed quotes):
       - Skip any leading valid shell env-var assignment tokens (`NAME=VALUE`, where `NAME` starts with ASCII alphabetic or `'_'`, continues with ASCII alphanumeric or `'_'`, is immediately followed by `'='`, and `VALUE` may contain quoted substrings including spaces or slashes such as `FOO="a b/c"` or `XDG_CONFIG_HOME=/home/testuser/.config`).
       - Extract the executable token immediately after any leading env assignments; reject if no executable token remains (e.g., `"FOO=1"` alone).
       - Validate that executable token: reject empty, NUL bytes, and any `..` path component (including `~/../evil`); accept clean absolute paths (`/usr/bin/vim`, `"/opt/my editor/vim"`), bare binary names with no `/` or `\` (`nvim`, `code`, `sh`), and **unquoted** Unix `~/...` paths with a non-empty remainder after `~/` and no `..` component (e.g., `~/.local/bin/nvim`, `~/bin/editor --wait`).
       - Reject quoted tilde paths (`'~/bin/nvim'`, `"~/bin/nvim"`, because POSIX `sh` does not expand `~` inside quotes), relative paths with separators (`./fake_editor`, `../fake_editor`, `bin/fake_editor`), and env-prefixed relative paths (`FOO=1 ./fake_editor`, `FOO="a b" ./fake_editor`, `X=1 bin/ed`).
     - Keep non-Unix executable validation strict (clean absolute paths or bare binary names; no relative separators or `..`).
  4. `src/popups/externaleditor.rs` — unset `PATH` fallback (`BUG-0105`):
     - In `sanitize_path(raw_path: Option<&OsStr>) -> Result<OsString>`:
       - When `raw_path` is `None` (unset `PATH`), on Unix (`#[cfg(unix)]`) return a safe absolute-only default system `PATH` (`"/usr/bin:/bin"`); on non-Unix return empty `OsString`.
       - When `raw_path` is `Some(raw)`, keep strict absolute-only filtering so `Some("")` or `Some(".:relative")` still sanitizes to empty `OsString` and fails closed.

Must still work:
  - Repo-local `core.editor` rejection, empty-env fallthrough, CWD-hijack rejection (`t17b_editor_rejects_relative_path_and_cwd_hijack`), target containment (`t17b_target_path_containment`), quoted commands with `$1` (`test_run_editor_quoted_command`), non-zero exit reporting (`test_run_editor_nonzero_exit_is_error`), and `ExternalEditorPopup::draw`.

Drops:
  - Unconditional leading `--` argument before the canonicalized editor target path (reverted per user decision D40 / `BUG-0103`; canonicalized paths never start with `-`, restoring standard POSIX `$1` editor wrappers and non-POSIX editors).

Tests:
  - `t18e_run_editor_passes_target_as_arg1_and_guards_dash_path` (`src/popups/externaleditor.rs` `mod tests`, `#[cfg(unix)]`): (a) runs `run_editor` with a command recording `$#` and `$1` and writing `"edited"` to `$1` -> asserts `$# == 1`, `$1` equals the target path (no `--`), and file contains `"edited"`; (b) creates `-dash.txt` in `dir.path()` and invokes `run_editor` with `Path::new("-dash.txt")` -> asserts `$# == 1`, `$1` does not start with `'-'`, and `-dash.txt` contains `"edited"`.
  - `t18e_validate_editor_allows_tilde_and_env_prefix_rejects_env_relative` (`src/popups/externaleditor.rs` `mod tests`, `#[cfg(unix)]`): asserts `validate_editor_command` accepts `"~/.local/bin/nvim"`, `"~/bin/editor --wait"`, `"XDG_CONFIG_HOME=/home/testuser/.config nvim"`, `"VIMRUNTIME=/opt/vim FOO=\"a b/c\" /usr/bin/vim -u NONE"`, and `"FOO=1 ~/bin/ed"`, and rejects `"FOO=1 ./fake_editor"`, `"FOO=\"a b\" ./fake_editor"`, `"X=1 bin/ed"`, `"FOO=1"`, `"~/../evil"`, `"~/"`, `"'~/bin/nvim'"`, and `"\"~/bin/nvim\""`; also runs `run_editor` with `"FOO=1 ./fake_editor"` against an executable `fake_editor` in `dir.path()` -> returns `Err` without executing it.
  - `t18e_unset_path_falls_back_to_system_dirs` (`src/popups/externaleditor.rs` `mod tests`, `#[cfg(unix)]`): asserts `sanitize_path(None)` is non-empty with every entry absolute (covering `/usr/bin` and `/bin`), `sanitize_path(Some(OsStr::new(".:relative")))` is empty, and `run_editor_with_path("sh -c 'printf ok > \"$1\"' sh", dir.path(), &file, None)` succeeds and writes `"ok"` to `&file`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'get_trusted_config_string' src/popups/externaleditor.rs && grep -q 'fn t18e_run_editor_passes_target_as_arg1_and_guards_dash_path' src/popups/externaleditor.rs && grep -q 'fn t18e_validate_editor_allows_tilde_and_env_prefix_rejects_env_relative' src/popups/externaleditor.rs && grep -q 'fn t18e_unset_path_falls_back_to_system_dirs' src/popups/externaleditor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 19: Zero-ignore supply-chain remediation & editor tokenizer hardening

### STEP 19A: Harden Unix Editor Tokenizer Against Shell Operators, Command Substitution, and `PATH=` Overrides

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 19A: Harden Unix editor command validation in `src/popups/externaleditor.rs` (`BUG-0107`) so unquoted shell operators, command substitutions, and leading `PATH=` overrides are rejected before `sh -c` runs.

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/externaleditor.rs
READ_ONLY_REFS:
  - src/popups/externaleditor.rs:200-390 (ShellWord, next_shell_word, extract_unix_editor_executable, validate_editor_command)
  - src/popups/externaleditor.rs:870-1015 (t18e_* editor tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change target containment (`resolve_contained_target`), `sanitize_path` fallback behavior, or non-Unix validation rules.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `validate_editor_command` (and `run_editor`) on Unix rejects unquoted shell control/pipeline/redirection/subshell operators, command substitutions (`$(...)` and backticks), and leading `PATH=` env overrides while continuing to accept valid quoted wrappers, non-`PATH` env prefixes, and `~/...` editor paths.

Contract & Behavior:
  1. `src/popups/externaleditor.rs` — Unix tokenizer and validator (`next_shell_word`, `extract_unix_editor_executable`, `validate_editor_command`):
     - Reject any unquoted shell metacharacter/operator (`;`, `&`, `|`, `<`, `>`, `(`, `)`, `\n`, `\r`) anywhere in the Unix editor command string (whether attached to an env prefix like `FOO=1;./fake_editor vi` or `FOO=1;vi`, attached to the executable like `~/bin/nvim;./fake_editor`, or separating trailing commands like `vi && ./fake_editor` or `vi | ./fake_editor`).
     - Reject command substitution syntax (`$(` and backtick `` ` ``) whenever it appears unquoted OR inside double quotes (`"..."`) anywhere in the Unix editor command (e.g., `FOO=$(./fake_editor) vi`, `FOO="$(./fake_editor)" vi`, ``FOO=`./fake_editor` vi``). Note: inside single quotes (`'...'`), all characters remain literal and must NOT be treated as operators or substitutions, so wrappers like `sh -c 'printf ok > "$1" && true' sh` continue to work.
     - Reject any leading env-assignment prefix whose variable name is `PATH` (e.g., `PATH=.:/usr/bin fake_editor`, `PATH=/tmp fake_editor`) so inline `PATH=` overrides cannot bypass `sanitize_path`.
     - Preserve existing validation on the extracted executable token (non-empty, no NUL, no `..`, no relative path separators, unquoted `~/...` allowed, quoted `'~/...'`/`"~/..."` rejected, env-only commands like `FOO=1` rejected).

Must still work:
  - All existing `externaleditor` tests (`t18e_run_editor_passes_target_as_arg1_and_guards_dash_path`, `t18e_validate_editor_allows_tilde_and_env_prefix_rejects_env_relative`, `t18e_unset_path_falls_back_to_system_dirs`, `test_run_editor_quoted_command`, `t17b_editor_rejects_relative_path_and_cwd_hijack`, `t17b_target_path_containment`).
  - Single-quoted `sh -c '...'` editor wrappers containing `>`, `&&`, `$#`, `$1`.
  - Non-`PATH` env-assignment prefixes (`XDG_CONFIG_HOME=/home/testuser/.config nvim`, `VIMRUNTIME=/opt/vim FOO="a b/c" /usr/bin/vim -u NONE`).

Drops: none

Tests:
  - `t19a_rejects_shell_operators_command_subst_and_path_override` (`src/popups/externaleditor.rs` `mod tests`, `#[cfg(unix)]`): calls `validate_editor_command` on `"FOO=1;./fake_editor vi"`, `"FOO=$(./fake_editor) vi"`, `"FOO=\"$(./fake_editor)\" vi"`, ``"FOO=`./fake_editor` vi"``, `"~/bin/nvim;./fake_editor"`, `"PATH=.:/usr/bin fake_editor"`, `"FOO=1;vi"`, `"vi && ./fake_editor"`, and `"vi | ./fake_editor"` -> every case returns `Err`; also runs `run_editor` with `"FOO=1;./fake_editor vi"` and `"PATH=.:/usr/bin fake_editor"` against an executable `fake_editor` in `dir.path()` -> returns `Err` without creating the marker file.
  - `t19a_allows_single_quoted_operators_and_non_path_env` (`src/popups/externaleditor.rs` `mod tests`, `#[cfg(unix)]`): calls `validate_editor_command` with `"sh -c 'printf ok > \"$1\" && true' sh"` and `"EDITOR_OPT=1 XDG_CONFIG_HOME=/home/testuser/.config nvim"` -> returns `Ok(())`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t19a_rejects_shell_operators_command_subst_and_path_override' src/popups/externaleditor.rs && grep -q 'fn t19a_allows_single_quoted_operators_and_non_path_env' src/popups/externaleditor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 19B: Eliminate `heapless 0.8` From the Dependency Graph

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 19B: Eliminate `heapless 0.8.0` (`BUG-0060`, `RUSTSEC-2026-0574..0582`) from `Cargo.lock` by upgrading `gix` / `faster-hex` (and bumping workspace MSRV if required by upstream) while keeping all `asyncgit` git operations passing.

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/Cargo.toml
  - Cargo.toml
  - Cargo.lock
  - filetreelist/Cargo.toml
  - git2-hooks/Cargo.toml
  - git2-testing/Cargo.toml
  - invalidstring/Cargo.toml
  - scopetime/Cargo.toml
  - .clippy.toml
  - .github/workflows/ci.yml
  - asyncgit/src/*.rs
  - asyncgit/src/sync/*.rs
READ_ONLY_REFS:
  - deny.toml:17-68 ([advisories] and [bans])
  - asyncgit/src/sync/repository.rs (gix_repo)
  - asyncgit/src/sync/status.rs (gix status usage)
  - asyncgit/src/sync/logwalker.rs (gix revwalk usage)
  - asyncgit/src/error.rs (GixError conversions)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES (including `deny.toml`, which is updated in STEP 19D). Do not add `#[allow(...)]` or disable `gix` features used by `asyncgit` (`mailmap`, `revision`, `sha1`, `sha256`, `status`).

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `Cargo.lock` contains zero `heapless 0.8.x` packages (eliminating the `RUSTSEC-2026-0574..0582` dependency chain through `gix` -> `faster-hex`), all workspace crates compile and pass tests cleanly, and workspace/CI MSRV metadata matches the resolved dependency graph.

Contract & Behavior:
  1. `asyncgit/Cargo.toml` and `Cargo.lock`:
     - Upgrade `gix` (and/or its lockfile dependency chain through `gix-hash` / `gix-packetline` / `faster-hex`) so `cargo tree --locked -i heapless` produces no `heapless v0.8.*` entry (either `heapless` is absent or only `>= 0.9.4` is present).
     - Keep `asyncgit`'s existing `gix` capabilities working (`mailmap`, `max-performance`, `revision`, `sha1`, `sha256`, `status`) and adapt any breaking `gix` API signatures in `asyncgit/src/*.rs` / `asyncgit/src/sync/*.rs` without changing `asyncgit`'s public API or behavior.
     - If no published `gix` release eliminates `heapless 0.8.0` via `faster-hex`, report `Blocked` with the exact `cargo tree -i heapless` output rather than adding workarounds or ignores.
  2. Workspace MSRV alignment (`D43`):
     - If the upgraded `gix` / `faster-hex` dependency tree requires a Rust version higher than `1.88`, update `rust-version` across all 7 workspace `Cargo.toml` manifests (`Cargo.toml`, `asyncgit/Cargo.toml`, `filetreelist/Cargo.toml`, `git2-hooks/Cargo.toml`, `git2-testing/Cargo.toml`, `invalidstring/Cargo.toml`, `scopetime/Cargo.toml`), `msrv` in `.clippy.toml`, and the MSRV matrix version in `.github/workflows/ci.yml` to that minimum required version (and `<=` the pinned toolchain in `rust-toolchain.toml`).
     - If `1.88` still satisfies every package in `Cargo.lock`, leave `1.88` unchanged.
     - Ensure `Cargo.toml` and member `Cargo.toml` formatting remains valid for `tombi` (and `.github/workflows/ci.yml` remains valid YAML).

Must still work:
  - All `asyncgit` status, revlog, tags, commits_info, SHA-1/SHA-256, and mailmap tests (`cargo test --workspace --locked`).
  - `cargo clippy --workspace --all-targets -- -D warnings`.

Drops:
  - If upstream `gix`/`faster-hex` requires `rust-version > 1.88`, MSRV `1.88` support is raised to the minimum Rust version required by the resolved lockfile (approved in D43).

Tests:
  - Dependency-graph check (`POST_GATE`): `! cargo tree --locked -i heapless 2>/dev/null | grep -qE '^heapless v0\.8\.'` exits `0`.
  - Full workspace test suite: `cargo test --workspace --locked` passes with all existing `asyncgit` and `gitui` tests green.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! cargo tree --locked -i heapless 2>/dev/null | grep -qE '^heapless v0\.8\.'

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 19C: Replace `syntect` and `two-face` With a `bincode`-Free Syntax Highlighter

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 19C: Replace `syntect` and `two-face` with a `bincode`-free syntax highlighter (`RUSTSEC-2025-0141`, D42) while preserving `SyntaxText`, `AsyncSyntaxJob`, and `Theme.syntax` fallback behavior.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - src/ui/syntax_text.rs
  - src/ui/style.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/mod.rs (re-exports AsyncSyntaxJob, SyntaxText)
  - src/components/syntax_text.rs (SyntaxTextComponent caller)
  - src/popups/blame_file.rs (BlameFilePopup caller)
  - deny.toml:4-16 (allowed permissive license list)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES (including `deny.toml`, which is updated in STEP 19D, and `src/components/syntax_text.rs` / `src/popups/blame_file.rs`, whose call sites must continue working unchanged). Do not introduce any crate that depends on `bincode`, `heapless 0.8`, or non-permissive/copyleft licenses outside `deny.toml`'s allowlist.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `syntect`, `two-face`, and `bincode` are completely removed from `Cargo.toml` and `Cargo.lock`; syntax highlighting in `SyntaxText` and `AsyncSyntaxJob` highlights common programming languages (including Rust, JSON, TOML, Markdown, shell, Python, JS/TS, C/C++, Go, YAML, HTML/CSS) using a `bincode`-free Rust highlighter (such as `lumis`, `arborium`, or `tree-sitter-highlight` with curated grammars) and renders cleanly to `ratatui::text::Text`.

Contract & Behavior:
  1. `Cargo.toml` and `Cargo.lock`:
     - Remove `syntect`, `two-face`, and the `syntect`-specific Cargo features `regex-fancy` and `regex-onig` (removing `"regex-fancy"` from `default`).
     - Add a `bincode`-free syntax highlighting crate (permissively licensed per `deny.toml`, compatible with Linux `gnu`, Linux `musl`, and workspace MSRV, with zero RustSec advisories).
  2. `src/ui/syntax_text.rs`:
     - Preserve the public API used by `src/ui/mod.rs`, `src/ui/style.rs`, `src/components/syntax_text.rs`, and `src/popups/blame_file.rs`:
       - `pub const DEFAULT_SYNTAX_THEME: &str` (valid built-in dark theme name for the new highlighter).
       - `SyntaxText::new(text: String, file_path: &Path, params: &RunParams<AsyncAppNotification, ProgressPercent>, syntax: &str) -> asyncgit::Result<Self>`
       - `SyntaxText::path(&self) -> &Path`, `SyntaxText::is_empty(&self) -> bool`, `SyntaxText::generation(&self) -> u64`
       - `impl<'a> From<&'a SyntaxText> for ratatui::text::Text<'a>`
       - `AsyncSyntaxJob` (`new`, `with_generation`, `result`, `impl AsyncJob`)
     - Highlighting behavior:
       - Detect language from `file_path` (extension/filename); unknown or plain-text files render cleanly as unstyled lines without error.
       - Preserve exact line count and line text (including empty lines and non-ASCII UTF-8 characters — never slice mid-UTF-8 char boundary or panic on empty input).
       - Resolve `syntax` against the new highlighter's built-in themes; if `syntax` is unknown (including legacy `syntect` names such as `"base16-eighties.dark"` or `"InspiredGitHub"`), log a warning/error and fall back cleanly to `DEFAULT_SYNTAX_THEME` without panicking or returning `Err`.
       - Continue sending `AsyncAppNotification::SyntaxHighlighting(SyntaxHighlightProgress::Progress)` updates via `AsyncProgressBuffer` during highlighting.
  3. `src/ui/style.rs` and `THEMES.md`:
     - Update the `syntect` doc comment in `src/ui/style.rs` (keeping `Theme.syntax` defaulted to `DEFAULT_SYNTAX_THEME.to_string()`).
     - Update `THEMES.md`'s `Syntax Highlighting` section and default-value table row to document the new default syntax theme name, built-in theme selection, and the removal of `.tmTheme` loading.

Must still work:
  - `SyntaxTextComponent` (`src/components/syntax_text.rs` tests) and `BlameFilePopup` (`src/popups/blame_file.rs`) without code changes in those files.
  - Existing `theme.ron` files specifying `syntax: Some("base16-eighties.dark")` or another legacy `syntect` theme name load without error and highlight using the fallback default theme.
  - `src/ui/style.rs` theme tests asserting `theme.syntax == DEFAULT_SYNTAX_THEME`.

Drops:
  - Loading custom TextMate `.tmTheme` files from `~/.config/gitui/<name>.tmTheme` (replaced by built-in highlighter themes; unknown `syntax` names fall back cleanly to `DEFAULT_SYNTAX_THEME`, approved in D42).
  - The `syntect`-specific Cargo feature flags `regex-fancy` and `regex-onig` (approved in D42).

Tests:
  - `t19c_syntax_text_highlights_known_language_and_falls_back_cleanly` (`src/ui/syntax_text.rs` `mod tests`): runs `SyntaxText::new` on (a) a multi-line Rust snippet (`"fn main() {\n    let x = \"héllo\";\n}\n"`) with `Path::new("main.rs")` and `DEFAULT_SYNTAX_THEME` -> converts to `ratatui::text::Text`, asserts line count is 3, concatenated span text per line matches the input lines verbatim, and at least one span carries a foreground color (`Style.fg.is_some()`); (b) an unknown extension `Path::new("notes.unknownext")` and empty input `""` -> succeeds without panic and preserves text.
  - `t19c_unknown_syntax_theme_falls_back_to_default` (`src/ui/syntax_text.rs` `mod tests`): runs `SyntaxText::new` with `syntax = "nonexistent-legacy-theme.tmTheme"` on Rust code -> returns `Ok` and produces highlighted `ratatui::text::Text` matching the input text without panicking.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! cargo tree --locked -i bincode 2>/dev/null | grep -q '^bincode ' && grep -q 'fn t19c_syntax_text_highlights_known_language_and_falls_back_cleanly' src/ui/syntax_text.rs && grep -q 'fn t19c_unknown_syntax_theme_falls_back_to_default' src/ui/syntax_text.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 19D: Empty `deny.toml` Advisory Ignores and Verify Linux/MSRV Supply-Chain Gates

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 19D: Set `[advisories].ignore = []` in `deny.toml`, prune obsolete `[bans].skip-tree` entries, and prove `cargo deny --offline check` passes with zero advisory exceptions.

[SCOPE_LOCK]
ALLOWED_FILES:
  - deny.toml
READ_ONLY_REFS:
  - Cargo.toml
  - Cargo.lock
  - .github/workflows/ci.yml
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not relax `unsound = "all"`, `multiple-versions = "deny"`, `unknown-registry = "deny"`, or `unknown-git = "deny"`, and do not add any copyleft license to `[licenses].allow`.

[PRE_GATE]
! cargo tree --locked -i heapless 2>/dev/null | grep -qE '^heapless v0\.8\.' && ! cargo tree --locked -i bincode 2>/dev/null | grep -q '^bincode '

[MUTATION_SPEC]
Goal: `deny.toml` has an empty `[advisories].ignore = []` list with `unsound = "all"`, zero unmatched `skip-tree` warnings, and `cargo deny --offline check` exits `0` across advisories, bans, licenses, and sources for both `x86_64-unknown-linux-gnu` and `x86_64-unknown-linux-musl`.

Contract & Behavior:
  1. `deny.toml`:
     - Replace `[advisories].ignore = [...]` with `ignore = []` (removing `RUSTSEC-2025-0141` and `RUSTSEC-2026-0574..0582`). Keep `unsound = "all"`.
     - Reconcile `[bans].skip-tree` for the updated dependency graph from STEPS 19B–19C: remove any obsolete/unmatched entries (so `cargo deny --offline check` emits no `unmatched-skip-root` warnings) and add only minimal justified `skip-tree` entries if a transitive crate in the new dependency graph legitimately brings a duplicate version.
     - If a permissively licensed transitive crate from STEP 19C requires a standard permissive SPDX identifier not yet listed (e.g., `Unlicense` or `Unicode-DFS-2016`), add only that permissive identifier to `[licenses].allow`; never allow copyleft/weak-copyleft licenses beyond the existing `MPL-2.0`.
     - Verify `cargo deny --offline check` exits `0` with zero errors and zero `unmatched-skip-root` warnings.

Must still work:
  - Strict `cargo-deny` policy: `unsound = "all"`, `multiple-versions = "deny"`, `unknown-registry = "deny"`, `unknown-git = "deny"`, and both Linux targets (`x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`).

Drops: none

Tests:
  - Supply-chain gate (`POST_GATE`): `cargo deny --offline check` exits `0` with `ignore = []`, `unsound = "all"`, and no `unmatched-skip-root` warnings.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && cargo deny --offline check && ! cargo deny --offline check 2>&1 | grep -qF 'unmatched-skip-root' && grep -qE '^ignore = \[\]$' deny.toml && grep -qE '^unsound = "all"$' deny.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 20: Supply-Chain Completion & Phase 19 Review Fixes

### STEP 20A: Replace `syntect`/`two-face` With a `bincode`-Free Highlighter and Migrate `emoji.rs` to `std::sync::LazyLock`

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 20A: Replace `syntect` and `two-face` with a `bincode`-free syntax highlighter (`TASK-0167`, `RUSTSEC-2025-0141`, D42) and migrate `src/components/utils/emoji.rs` to `std::sync::LazyLock` (`TASK-0169`, D46) while dropping direct `once_cell` and preserving `SyntaxText`, `AsyncSyntaxJob`, and `Theme.syntax` fallback behavior.

[SCOPE_LOCK]
ALLOWED_FILES:
  - Cargo.toml
  - Cargo.lock
  - src/components/utils/emoji.rs
  - src/ui/syntax_text.rs
  - src/ui/style.rs
  - THEMES.md
READ_ONLY_REFS:
  - src/ui/mod.rs (re-exports AsyncSyntaxJob, SyntaxText)
  - src/components/syntax_text.rs (SyntaxTextComponent caller)
  - src/popups/blame_file.rs (BlameFilePopup caller)
  - deny.toml:4-16 (allowed permissive license list)
  - tombi.toml:4-8 (no multi-line inline tables in Cargo.toml)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES (including `deny.toml`, which is updated in STEP 20B, and `src/components/syntax_text.rs` / `src/popups/blame_file.rs`, whose call sites must keep working unchanged). Do not write multi-line inline tables in `Cargo.toml`, and do not introduce any crate that depends on `bincode`, `heapless 0.8`, or non-permissive/copyleft licenses outside `deny.toml`'s allowlist.

[PRE_GATE]
true

[MUTATION_SPEC]
Goal: `syntect`, `two-face`, `bincode`, and direct `once_cell` are removed from `Cargo.toml` and `Cargo.lock`; `src/components/utils/emoji.rs` uses `std::sync::LazyLock` (clearing `clippy::non_std_lazy_statics` under MSRV `1.95`); and `SyntaxText`/`AsyncSyntaxJob` highlight common programming languages (including Rust, JSON, TOML, Markdown, shell/Bash, Python, JS/TS, C/C++, Go, YAML, HTML/CSS) with a `bincode`-free Rust highlighter (such as `arborium` + `arborium-theme`) rendering cleanly to `ratatui::text::Text`.

Contract & Behavior:
  1. `src/components/utils/emoji.rs` (`TASK-0169`):
     - Replace `once_cell::sync::Lazy` on `EMOJI_REPLACER` with `std::sync::LazyLock` (`LazyLock::new(gh_emoji::Replacer::new)`), removing `use once_cell::sync::Lazy;`.
     - Preserve `pub fn emojifi_string(s: String) -> String` behavior verbatim.
  2. `Cargo.toml` and `Cargo.lock` (`TASK-0167`):
     - Remove `syntect`, `two-face`, `once_cell`, and the `syntect`-specific Cargo features `regex-fancy` and `regex-onig` (removing `"regex-fancy"` from `default`).
     - Add a `bincode`-free, permissively licensed (`MIT`/`Apache-2.0` per `deny.toml`) syntax highlighting crate (e.g., `arborium` 2.18 + `arborium-theme` with curated common language grammars) compatible with Linux `gnu`, Linux `musl`, and MSRV `1.95`, with zero RustSec advisories and zero duplicate crate versions.
     - Format multi-feature dependencies with a standard TOML subtable (e.g., `[dependencies.arborium]`) or single-line inline table — never a multi-line inline table (`tombi.toml:4-8`).
  3. `src/ui/syntax_text.rs` (`TASK-0167`):
     - Preserve the exact public API used by `src/ui/mod.rs`, `src/ui/style.rs`, `src/components/syntax_text.rs`, and `src/popups/blame_file.rs`:
       - `pub const DEFAULT_SYNTAX_THEME: &str` (valid built-in dark theme name for the new highlighter).
       - `SyntaxText::new(text: String, file_path: &Path, params: &RunParams<AsyncAppNotification, ProgressPercent>, syntax: &str) -> asyncgit::Result<Self>`
       - `SyntaxText::path(&self) -> &Path`, `SyntaxText::is_empty(&self) -> bool`, `SyntaxText::generation(&self) -> u64`
       - `impl<'a> From<&'a SyntaxText> for ratatui::text::Text<'a>`
       - `AsyncSyntaxJob` (`new`, `with_generation`, `result`, `impl AsyncJob`)
     - Use `std::sync::LazyLock` (never `once_cell`) for any lazy global state.
     - Detect language from `file_path` (extension/filename); unknown or plain-text files render cleanly as unstyled lines without error.
     - Preserve exact line count and line text (including empty lines, trailing newlines, CRLF, and multi-byte UTF-8 characters — never slice mid-UTF-8 char boundary or panic on empty input).
     - Resolve `syntax` against the new highlighter's built-in themes; if `syntax` is unknown (including legacy `syntect` names such as `"base16-eighties.dark"` or `"InspiredGitHub"`), log a warning/error and fall back cleanly to `DEFAULT_SYNTAX_THEME` without panicking or returning `Err`.
     - Continue sending `AsyncAppNotification::SyntaxHighlighting(SyntaxHighlightProgress::Progress)` updates via `AsyncProgressBuffer` during highlighting.
  4. `src/ui/style.rs` and `THEMES.md`:
     - Update the `syntect` doc comment in `src/ui/style.rs` (keeping `Theme.syntax` defaulted to `DEFAULT_SYNTAX_THEME.to_string()`).
     - Update `THEMES.md`'s `Syntax Highlighting` section and default-value table row to document the new default syntax theme name, built-in theme selection, and the removal of `.tmTheme` loading.

Must still work:
  - `SyntaxTextComponent` (`src/components/syntax_text.rs` tests) and `BlameFilePopup` (`src/popups/blame_file.rs`) without code changes in those files.
  - Existing `theme.ron` files specifying `syntax: Some("base16-eighties.dark")` or another legacy `syntect` theme name load without error and highlight using `DEFAULT_SYNTAX_THEME`.
  - `src/ui/style.rs` theme tests asserting `theme.syntax == DEFAULT_SYNTAX_THEME` and `emojifi_string` under the default `ghemoji` feature.

Drops:
  - Loading custom TextMate `.tmTheme` files from `~/.config/gitui/<name>.tmTheme` (replaced by built-in highlighter themes; unknown `syntax` names fall back cleanly to `DEFAULT_SYNTAX_THEME`, approved in D42).
  - The `syntect`-specific Cargo feature flags `regex-fancy` and `regex-onig` (approved in D42).

Tests:
  - `t20a_emoji_replaces_markdown_shortcodes` (`src/components/utils/emoji.rs` `mod tests`): calls `emojifi_string(":hammer: fix".into())` -> returns `"🔨 fix"`, and `emojifi_string("plain text".into())` -> returns `"plain text"`.
  - `t20a_syntax_text_highlights_known_language_and_falls_back_cleanly` (`src/ui/syntax_text.rs` `mod tests`): runs `SyntaxText::new` on (a) a multi-line Rust snippet (`"fn main() {\n    let x = \"héllo\";\n}\n"`) with `Path::new("main.rs")` and `DEFAULT_SYNTAX_THEME` -> converts to `ratatui::text::Text`, asserts line count is 3, concatenated span text per line matches the input lines verbatim, and at least one span carries a foreground color (`Style.fg.is_some()`); (b) an unknown extension `Path::new("notes.unknownext")` and empty input `""` -> succeeds without panic and preserves text.
  - `t20a_unknown_syntax_theme_falls_back_to_default` (`src/ui/syntax_text.rs` `mod tests`): runs `SyntaxText::new` with `syntax = "nonexistent-legacy-theme.tmTheme"` on Rust code -> returns `Ok` and produces highlighted `ratatui::text::Text` matching the input text without panicking.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && ! cargo tree --locked -i bincode 2>/dev/null | grep -q '^bincode ' && ! grep -qE '^once_cell[[:space:]]*=' Cargo.toml && grep -q 'LazyLock' src/components/utils/emoji.rs && grep -q 'fn t20a_emoji_replaces_markdown_shortcodes' src/components/utils/emoji.rs && grep -q 'fn t20a_syntax_text_highlights_known_language_and_falls_back_cleanly' src/ui/syntax_text.rs && grep -q 'fn t20a_unknown_syntax_theme_falls_back_to_default' src/ui/syntax_text.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 20B: Align `git2-hooks` `gix-path`, Drop Unused `parking_lot_core`, and Empty `deny.toml` Advisory Ignores

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20B: Bump `git2-hooks/Cargo.toml` `gix-path` to `"0.14"`, drop unused direct `parking_lot_core` from root `Cargo.toml`, set `[advisories].ignore = []` in `deny.toml`, and reconcile `[bans].skip-tree` so `cargo deny --offline check` passes cleanly (`BUG-0109`, `TASK-0168`, D45).

[SCOPE_LOCK]
ALLOWED_FILES:
  - git2-hooks/Cargo.toml
  - Cargo.toml
  - Cargo.lock
  - deny.toml
READ_ONLY_REFS:
  - git2-hooks/src/hookspath.rs:300-306 (gix_path::env::shell sole call site)
  - .github/workflows/ci.yml:125-135 (cargo deny check CI job)
  - tombi.toml:4-8 (TOML formatting rules)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not relax `unsound = "all"`, `multiple-versions = "deny"`, `unknown-registry = "deny"`, or `unknown-git = "deny"`, do not add any copyleft license to `[licenses].allow`, and do not add `gix-path`, `gix-trace`, or `gix-validate` to `[bans].skip-tree`.

[PRE_GATE]
! cargo tree --locked -i heapless 2>/dev/null | grep -qE '^heapless v0\.8\.' && ! cargo tree --locked -i bincode 2>/dev/null | grep -q '^bincode '

[MUTATION_SPEC]
Goal: `git2-hooks` shares `gix-path 0.14.x` with `gix 0.91.0` (eliminating `gix-path`, `gix-trace`, and `gix-validate` duplicates), unused `parking_lot_core = "0.9"` is removed from root `Cargo.toml`, `deny.toml` has `[advisories].ignore = []` with `unsound = "all"`, and `cargo deny --offline check` exits `0` with zero errors, zero `unmatched-skip-root` warnings, and zero `advisory-not-detected` warnings.

Contract & Behavior:
  1. `git2-hooks/Cargo.toml` and `Cargo.lock` (`BUG-0109`):
     - Bump `gix-path` from `"0.12"` to `"0.14"`, eliminating `gix-path 0.12.x`, `gix-trace 0.1.x`, and `gix-validate 0.11.x` from `Cargo.lock`.
  2. `Cargo.toml` and `Cargo.lock` (`BUG-0109`, D45):
     - Remove the unused direct dependency `parking_lot_core = "0.9"` from root `Cargo.toml`. Keep `jiff = "0.2"` in root `Cargo.toml` (dev-dependency `env_logger 0.11.9` pins `jiff 0.2.x` in `Cargo.lock` regardless).
  3. `deny.toml` (`BUG-0109`, `TASK-0168`):
     - Replace `[advisories].ignore = [...]` with `ignore = []` (removing `RUSTSEC-2025-0141` and `RUSTSEC-2026-0574..0582`). Keep `unsound = "all"`.
     - Reconcile `[bans].skip-tree` for the updated dependency graph: prune any obsolete/unmatched entries (so `cargo deny --offline check` emits zero `unmatched-skip-root` warnings) and add minimal justified `skip-tree` entries only for upstream transitive duplicates that cannot be unified in workspace manifests (`jiff`, `parking_lot`, `parking_lot_core`, `lock_api`), with concise comments naming the upstream crates causing each split. Never skip `gix-path`, `gix-trace`, or `gix-validate`.
     - Keep `[licenses].allow` permissive-only (do not add copyleft/weak-copyleft licenses).

Must still work:
  - `git2-hooks` builds and passes all hook execution tests using `gix_path::env::shell()`.
  - Strict `cargo-deny` policy: `unsound = "all"`, `multiple-versions = "deny"`, `unknown-registry = "deny"`, `unknown-git = "deny"`, and both Linux targets (`x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`).

Drops: none

Tests:
  - Supply-chain gate (`POST_GATE`): `cargo deny --offline check` exits `0` with `ignore = []`, `unsound = "all"`, zero `unmatched-skip-root` or `advisory-not-detected` warnings, `gix-path = "0.14"` in `git2-hooks/Cargo.toml`, and no direct `parking_lot_core` entry in root `Cargo.toml`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && cargo deny --offline check && ! cargo deny --offline check 2>&1 | grep -qE 'unmatched-skip-root|advisory-not-detected' && ! grep -qE '^parking_lot_core[[:space:]]*=' Cargo.toml && grep -qE '^gix-path = "0\.14"$' git2-hooks/Cargo.toml && grep -qE '^ignore = \[\]$' deny.toml && grep -qE '^unsound = "all"$' deny.toml

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 20C: Reject POSIX `\\\n` Line Continuation Bypasses in Unix External Editor Validator

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20C: Reject unquoted and double-quoted POSIX backslash-newline (`\\\n`) line continuations in `src/popups/externaleditor.rs` so attackers cannot bypass `$()`, `PATH=`, or relative-executable checks (`BUG-0110`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/popups/externaleditor.rs
READ_ONLY_REFS:
  - src/popups/externaleditor.rs:198-370 (consume_single_quoted, consume_double_quoted, next_shell_word, extract_unix_editor_executable)
  - src/popups/externaleditor.rs:1054-1120 (t19a_* Unix editor validation tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not weaken any existing `t17b_*`, `t18e_*`, or `t19a_*` tests or break single-quoted shell arguments.

[PRE_GATE]
grep -q 'LazyLock' src/components/utils/emoji.rs

[MUTATION_SPEC]
Goal: POSIX backslash-newline (`\\\n`) line continuations in unquoted or double-quoted Unix editor commands are rejected before `/bin/sh -c` execution so they cannot hide `$(...)` command substitution, `PATH=` overrides, or prefix env assignments before a relative executable (`BUG-0110`).

Contract & Behavior:
  1. `src/popups/externaleditor.rs` (`#[cfg(unix)]` tokenizer):
     - In `consume_double_quoted`: when `qch == '\\'` and the next character is `'\n'`, return `Err` (e.g., `bail!("editor command must not contain line continuation")`) instead of consuming `'\n'` and continuing, closing double-quoted splits such as `true "$\\\n(./fake_editor)"`.
     - In `next_shell_word`: when unquoted `ch == '\\'` and the next character is `'\n'`, return `Err` (e.g., `bail!("editor command must not contain line continuation")`) instead of pushing `'\n'` and setting `saw_quote_or_escape`, closing unquoted splits such as `PA\\\nTH=. fake_editor`, `FO\\\nO=1 ./fake_editor`, and `\\\nFOO=1 ./fake_editor`.
     - Keep single-quoted content literal (POSIX `/bin/sh` does not strip `\\\n` inside single quotes) and preserve standard backslash escapes (`\"`, `\\`, `\$`, `` \` ``, `\ `).

Must still work:
  - All existing `t17b_*`, `t18e_*`, and `t19a_*` external editor tests, including single-quoted shell snippets (`sh -c 'printf ok > "$1" && true' sh`), non-`PATH` env prefixes (`EDITOR_OPT=1 ...`), and escaped spaces/quotes/dollar signs.

Drops: none

Tests:
  - `t20c_rejects_posix_line_continuation_bypasses` (`src/popups/externaleditor.rs` `#[cfg(unix)]`): asserts `validate_editor_command` returns `Err` for `"true \"$\\\n(./fake_editor)\""`, `"PA\\\nTH=. fake_editor"`, `"FO\\\nO=1 ./fake_editor"`, and `"\\\nFOO=1 ./fake_editor"`; also creates an executable `./fake_editor` writing a marker file in a temp `work_dir` and calls `run_editor` for `"true \"$\\\n(./fake_editor)\""`, `"PA\\\nTH=. fake_editor"`, and `"FO\\\nO=1 ./fake_editor"` -> every call returns `Err` and the marker file is never created.
  - `t20c_allows_valid_escapes_and_single_quoted_backslash_newline` (`src/popups/externaleditor.rs` `#[cfg(unix)]`): asserts `validate_editor_command` returns `Ok(())` for `"sh -c 'printf ok > \"$1\"' sh"`, `"EDITOR_OPT=\"a\\$b\" nvim"`, and `"sh -c 'printf \"%s\" \"\\\n\" > \"$1\"' sh"`.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t20c_rejects_posix_line_continuation_bypasses' src/popups/externaleditor.rs && grep -q 'fn t20c_allows_valid_escapes_and_single_quoted_backslash_newline' src/popups/externaleditor.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 20D: Reset `AsyncLog::current_head` on `fetch_helper` Failure, Guard Pre-Spawn `pending`, and Add Error-Path Tests

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 20D: Clear `AsyncLog::current_head` when `fetch_helper` errors, ensure pre-spawn setup errors never stick `pending` to `true`, and add deterministic error-path and closed-channel `notify` unit tests in `asyncgit/src/revlog.rs` (`BUG-0111`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - asyncgit/src/revlog.rs
READ_ONLY_REFS:
  - asyncgit/src/revlog.rs:148-196 (AsyncLog::fetch)
  - asyncgit/src/revlog.rs:312-324 (AsyncLog::clear, AsyncLog::notify)
  - asyncgit/src/sync/commit_filter.rs:11-15 (SharedCommitFilterFn)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `AsyncLog`'s public signatures or panic inside worker or notification error paths.

[PRE_GATE]
grep -q 'LazyLock' src/components/utils/emoji.rs

[MUTATION_SPEC]
Goal: when `AsyncLog::fetch` hits a pre-spawn error or a background `fetch_helper` failure, it leaves `pending == false` and clears `current_head` to `None` so subsequent `fetch()` retries succeed without `HEAD` moving, and both error paths plus closed-channel `notify` are verified by deterministic unit tests (`BUG-0111`).

Contract & Behavior:
  1. `asyncgit/src/revlog.rs` (`AsyncLog::fetch`):
     - Do not leave `self.pending` stuck `true` if any fallible pre-spawn step (`self.clear()?`, `repo(&self.repo)?`, `self.current_head.lock()?`) returns `Err` (set `self.pending.store(true, Ordering::Relaxed)` only after all fallible pre-spawn setup succeeds right before `rayon_core::spawn`, or reset it via a guard on error).
     - Clone `arc_current_head = Arc::clone(&self.current_head)` into the `rayon_core::spawn` worker closure. When `Self::fetch_helper(...)` returns `Err(e)`, log `log::error!(...)` and reset `*head = None` on `arc_current_head` (handling a poisoned mutex gracefully without panicking) before setting `arc_pending.store(false, Ordering::Relaxed)` and calling `Self::notify(&sender)`.
     - Preserve `AsyncLog::notify` non-panicking behavior when the receiver is dropped (log error, do not panic).

Must still work:
  - `AsyncLog::fetch` returns `FetchStatus::Pending` while a fetch is running, `FetchStatus::NoChange` when `HEAD` has not changed after a successful fetch, and `FetchStatus::Started` when `HEAD` changes or after a failed fetch.
  - Existing `test_smoke_in_subdir` and `test_env_variables` tests in `asyncgit/src/revlog.rs`.

Drops: none

Tests:
  - `t20d_fetch_error_resets_current_head_and_allows_retry` (`asyncgit/src/revlog.rs` `mod tests`): initializes a temp repo (`repo_init()`), constructs `AsyncLog::new` with a `SharedCommitFilterFn` gated by an `Arc<AtomicBool>` that returns `Err(Error::Generic("transient failure".into()))` on the first fetch and `Ok(true)` on the second fetch -> first `fetch()` returns `Ok(FetchStatus::Started)`, receives `AsyncGitNotification::Log` on `rx` within a bounded timeout, asserts `!log.is_pending()` and `log.current_head().unwrap().is_none()`; flips the flag to succeed and calls `fetch()` again without moving `HEAD` -> returns `Ok(FetchStatus::Started)` (not `NoChange`), receives `AsyncGitNotification::Log`, and asserts `log.count().unwrap() >= 1` and `log.current_head().unwrap().is_some()`.
  - `t20d_pre_spawn_error_does_not_stick_pending_and_notify_survives_closed_channel` (`asyncgit/src/revlog.rs` `mod tests`): (a) initializes a temp repo (`repo_init()`), constructs `AsyncLog::new`, poisons `log.current` via `std::panic::catch_unwind` so `head_changed()` succeeds and `clear()` returns `Err`, calls `log.fetch()` -> returns `Err` and asserts `!log.is_pending()`; (b) drops the `crossbeam_channel::Receiver` and calls `AsyncLog::notify(&tx)` -> completes without panicking.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t20d_fetch_error_resets_current_head_and_allows_retry' asyncgit/src/revlog.rs && grep -q 'fn t20d_pre_spawn_error_does_not_stick_pending_and_notify_survives_closed_channel' asyncgit/src/revlog.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 21: Syntax Highlighter Fixes & Unified Role-Based Theme Customizability

### STEP 21A: Apply `theme.foreground`, Layer Nested Spans, Use `O(M log M)` Sweep, and Strengthen `SyntaxText` Tests
* **Restaged:** 1

* **Recommended Command:** `/boost`

```text
[STEP_ID]
STEP 21A: Apply `theme.foreground` as base style, layer nested span styles outer-to-inner with an `O(M log M)` sweep in `build_syntax_line`, and strengthen `src/ui/syntax_text.rs` tests for non-default themes, base foreground, and nested spans (Phase 20 `F1`, `F2`, `F4`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/syntax_text.rs
READ_ONLY_REFS:
  - src/ui/syntax_text.rs:96-109 (resolve_theme)
  - src/ui/syntax_text.rs:156-285 (arborium_style_to_tui, resolve_spans, build_syntax_line)
  - src/ui/syntax_text.rs:572-643 (existing syntax_text tests)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `SyntaxText`'s public struct or `AsyncSyntaxJob` signatures.

[PRE_GATE]
grep -q 'arborium_theme' src/ui/syntax_text.rs

[MUTATION_SPEC]
Goal: unhighlighted text and modifier-only spans inherit `theme.foreground` instead of emitting `fg: None`, nested spans layer outer-to-inner styles instead of dropping outer `fg`/modifiers, `build_syntax_line` runs in `O(M log M)` rather than `O(M^2)` on single-line minified files, and tests verify non-default themes, base foreground, and nested spans.

Contract & Behavior:
  1. `src/ui/syntax_text.rs` (`build_syntax_line`, `arborium_style_to_tui`, and `SyntaxText::highlight`):
     - Derive a base `ratatui::style::Style` from `theme.foreground` (using `Color::Rgb(fg.r, fg.g, fg.b)` when `Some`, falling back to `Style::default()` when `None`) and pass/apply it to `build_syntax_line` so both unhighlighted lines (`active.is_empty()`) and uncaptured segments inherit the theme's base foreground.
     - In `build_syntax_line`, replace the `O(M^2)` per-window `active.iter().filter(...)` scan with an `O(M log M)` sorted boundary/event sweep (maintaining active spans across segments) and compute each segment's `Style` by patching `base_style` with active spans ordered outer-to-inner (`(Reverse(span.end - span.start), span.pattern_index)` or equivalent nesting order) via `Style::patch`, so modifier-only inner spans (`italic`, `bold`, `strikethrough`) preserve outer `fg` and modifiers while inner `fg` overrides outer `fg`.
     - Coalesce adjacent segments with equal `Style` as before; handle empty lines and empty `active` slices without panicking.

Must still work:
  - `AsyncSyntaxJob` cancellation/generation tracking, UTF-8 boundary clamping, `\r\n` stripping, and fallback from unknown theme names to `DEFAULT_SYNTAX_THEME`.
  - Existing `t20a_syntax_text_highlights_known_language_and_falls_back_cleanly` and `t20a_unknown_syntax_theme_falls_back_to_default` tests.

Drops: none

Tests:
  - `t21a_non_default_theme_and_base_foreground_apply` (`src/ui/syntax_text.rs` `mod tests`): highlights a Rust snippet with `"dracula"` vs `"one-dark"` and a plain-text file (`"notes.unknownext"`) with `"one-dark"` -> `"dracula"` produces distinct foreground RGB colors from `"one-dark"`, and plain-text / uncaptured spans have `fg.is_some()` matching `theme.foreground`.
  - `t21a_nested_spans_layer_outer_fg_and_inner_modifiers_in_linearithmic_time` (`src/ui/syntax_text.rs` `mod tests`): (a) resolves nested `ArboriumSpan` captures (`"text.title"` outer + `"text.emphasis"` inner) through `resolve_spans` and `build_syntax_line` using `resolve_theme(DEFAULT_SYNTAX_THEME)` and its `theme.foreground` base style (since `arborium-markdown 2.18.2` only parses block-level Markdown with no inline emphasis capture/injection) -> uncaptured text inherits `theme.foreground`, the outer heading segment carries `text.title`'s fg and `Modifier::BOLD`, and the nested emphasized segment retains `text.title`'s fg together with both `Modifier::BOLD` and `Modifier::ITALIC`; (b) calls `build_syntax_line` directly with 10,000 overlapping/adjacent `ResolvedSpan`s on one line -> completes cleanly with merged/ordered spans and no quadratic stall.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t21a_non_default_theme_and_base_foreground_apply' src/ui/syntax_text.rs && grep -q 'fn t21a_nested_spans_layer_outer_fg_and_inner_modifiers_in_linearithmic_time' src/ui/syntax_text.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 21B: Unified Lenient Per-Field `theme.ron` Loader and Drop `save_patch` Rewriting
* **Restaged:** 1

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 21B: Replace `ThemePatchFile` and `OldThemeFile` with a single lenient per-field `theme.ron` loader accepting mixed `Some(x)` and bare `x` values, and remove `save_patch` so `theme.ron` is never rewritten on disk (`BUG-0101`, `D33`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
READ_ONLY_REFS:
  - src/ui/style.rs:64-369 (ThemePatchFile, OldThemeFile, deserialize_optional_string)
  - src/ui/style.rs:681-829 (save_patch, resolve_patch, load_with_notice, init)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not change `Theme` public method signatures or color defaults.

[PRE_GATE]
grep -q 'fn t21a_non_default_theme_and_base_foreground_apply' src/ui/syntax_text.rs

[MUTATION_SPEC]
Goal: any valid `theme.ron` (patch `Some(x)`, legacy bare `x`, or mixed `Some(x)` and bare `x` in the same file) loads through a single parser, and `gitui` never writes or modifies `theme.ron` on disk (`BUG-0101`, `D33`).

Contract & Behavior:
  1. `src/ui/style.rs` (unified theme file deserialization and `Theme::load_with_notice`):
     - Replace the separate `ThemePatchFile` and `OldThemeFile` structs with one unified `Deserialize` struct where every field (`base`, all `Color` fields, `use_selection_fg`, `line_break`, `syntax`) uses a generic lenient per-field deserializer that accepts either bare `T` or `Option<T>` (`Some(T)` / `None`), so `Some(x)` and bare `x` can be mixed freely per field in the same `theme.ron` file.
     - Remove `Theme::save_patch` and all file-writing calls from `load_with_notice` / `init` (`D33`).
     - Keep `resolve_patch` semantics: `base: None` (absent or `None`) applies onto `Theme::classic()` and returns the info notice naming `base: Some("amber")`; `base` `"amber"` / `"classic"` match trimmed and ASCII case-insensitively; unknown `base` logs a warning and falls back to `Theme::classic()`; unreadable/unparseable files log an error and fall back to `Theme::classic()`; missing file uses `Theme::default()` when `COLORTERM` is `truecolor`/`24bit` and `Theme::classic()` otherwise.

Must still work:
  - All existing `src/ui/style.rs` unit tests for `amber`/`classic` bases, case-insensitive `base`, base-less notice, and `COLORTERM` detection.

Drops:
  - automatic in-place conversion of legacy `theme.ron` files (`save_patch`) (`D33`).

Tests:
  - `t21b_mixed_some_and_bare_fields_load_without_rewriting_file` (`src/ui/style.rs` `mod tests`): writes a temp `theme.ron` mixing `base: "amber"`, bare `selected_tab: "Red"`, wrapped `command_fg: Some("Blue")`, bare `use_selection_fg: false`, and wrapped `line_break: Some("~")` -> `Theme::init_for` loads every override onto the amber base and the file's exact bytes on disk are unchanged.
  - `t21b_legacy_baseless_file_loads_classic_with_notice_and_never_rewrites` (`src/ui/style.rs` `mod tests`): writes a temp legacy bare-field `theme.ron` without `base` -> `Theme::load_with_notice` applies overrides onto `Theme::classic()`, returns `Some(notice)` mentioning `base: Some("amber")`, and leaves the file on disk untouched.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t21b_mixed_some_and_bare_fields_load_without_rewriting_file' src/ui/style.rs && grep -q 'fn t21b_legacy_baseless_file_loads_classic_with_notice_and_never_rewrites' src/ui/style.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 21C: Add Semantic Role Keys and Override Precedence to `theme.ron` Loader
* **Restaged:** 1

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 21C: Add the 10 optional semantic role keys (`canvas`, `panel`, `primary`, `bright`, `dim`, `rule`, `alert`, `add`, `delete`, `selection`) to the unified `theme.ron` loader with base -> role -> explicit per-field precedence (`D32`, `D47`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - src/ui/style.rs
READ_ONLY_REFS:
  - src/ui/style.rs:30-62 (Theme struct)
  - src/ui/style.rs:709-737 (resolve_patch)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not add `commandbar_key`, `commandbar_splitter`, `section_header`, or `info_title` here (`D48`).

[PRE_GATE]
grep -q 'fn t21b_mixed_some_and_bare_fields_load_without_rewriting_file' src/ui/style.rs

[MUTATION_SPEC]
Goal: users can customize `theme.ron` concisely via 10 semantic role keys (bare or `Some(Color)`), while explicit per-field keys always override any role-driven value (`D32`, `D47`).

Contract & Behavior:
  1. `src/ui/style.rs` (unified theme file struct and application order):
     - Add 10 optional `Color` role fields (using the same lenient `Some(Color)` / bare `Color` deserializer) to the unified theme file struct:
       - `canvas` -> `canvas_bg`
       - `panel` -> `panel_bg`, `cmdbar_bg`
       - `primary` -> `command_fg`, `diff_file_modified`, `commit_author`, `branch_fg`, `border_focused_fg`
       - `bright` -> `selected_tab`, `selection_fg`, `diff_file_moved`, `commit_hash`, `push_gauge_fg`, `tag_fg`, `block_title_focused`, `scroll_thumb_fg`
       - `dim` -> `disabled_fg`, `commit_time`
       - `rule` -> `push_gauge_bg`, `scroll_track_fg`, `rule_fg`
       - `alert` -> `danger_fg`, `attention_fg`
       - `add` -> `diff_line_add`, `diff_file_added`
       - `delete` -> `diff_line_delete`, `diff_file_removed`
       - `selection` -> `selection_bg`
     - Apply layers strictly in order: (1) resolved base (`Theme::default()` for `"amber"`, `Theme::classic()` for `"classic"` or absent `base`), (2) set semantic role keys onto their mapped `Theme` fields, (3) explicit per-field keys (`ThemePatch`), so explicit per-field keys always win regardless of field order in `theme.ron`.

Must still work:
  - Mixed `Some(x)` / bare `x` loading, base-less notice, and `use_selection_fg` / `line_break` / `syntax` per-field overrides.

Drops: none

Tests:
  - `t21c_semantic_roles_populate_mapped_fields_in_both_some_and_bare_forms` (`src/ui/style.rs` `mod tests`): loads a `theme.ron` with `base: "amber"` and all 10 role keys (mixing `Some(...)` and bare `Color`s) -> asserts every mapped `Theme` field equals its role's color.
  - `t21c_explicit_per_field_key_overrides_semantic_role` (`src/ui/style.rs` `mod tests`): loads a `theme.ron` setting both `primary: "Green"` and `branch_fg: "Cyan"` (with `branch_fg` appearing both before and after `primary` in two cases) -> `command_fg`/`commit_author` take `Green` and `branch_fg` takes `Cyan` in both cases.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'fn t21c_semantic_roles_populate_mapped_fields_in_both_some_and_bare_forms' src/ui/style.rs && grep -q 'fn t21c_explicit_per_field_key_overrides_semantic_role' src/ui/style.rs

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

### STEP 21D: Document Unified `theme.ron` Syntax, Semantic Roles, and Precedence in `THEMES.md`

* **Recommended Command:** `/goal`

```text
[STEP_ID]
STEP 21D: Update `THEMES.md` to document the unified lenient per-field `theme.ron` syntax, the 10 semantic role keys and their mapped fields, override precedence, and that `theme.ron` is never rewritten on disk (`TASK-0140`, `D32`, `D33`, `D37`).

[SCOPE_LOCK]
ALLOWED_FILES:
  - THEMES.md
READ_ONLY_REFS:
  - THEMES.md:1-136
  - src/ui/style.rs:30-62 (Theme fields and role mappings)
FORBIDDEN_SCOPE:
  - Any file not listed in ALLOWED_FILES. Do not modify Rust source files or add any UI command-bar banner (`D37`).

[PRE_GATE]
grep -q 'fn t21c_explicit_per_field_key_overrides_semantic_role' src/ui/style.rs

[MUTATION_SPEC]
Goal: `THEMES.md` accurately describes the Phase 21 `theme.ron` behavior—mixed `Some(x)`/bare `x` per field, no file rewriting on disk, the 10 semantic role keys with their exact `Theme` field mappings, and base -> role -> per-field precedence (`TASK-0140`).

Contract & Behavior:
  1. `THEMES.md`:
     - Remove the outdated statements that old full-format theme files are automatically converted/rewritten to patch format and that values must be wrapped in `Some` (`D33`, `BUG-0101`).
     - Document that `gitui` never writes or modifies `theme.ron` on disk, and that any field (including `base`) may be written with `Some(x)` or bare `x` mixed freely in one file.
     - Add a `Semantic Roles` section/table listing all 10 role keys (`canvas`, `panel`, `primary`, `bright`, `dim`, `rule`, `alert`, `add`, `delete`, `selection`) and the exact `Theme` fields each drives, plus an example `theme.ron` showing a role override alongside an explicit per-field override.
     - Document precedence clearly: resolved base (`amber` / `classic`) -> semantic role keys -> explicit per-field keys.

Must still work:
  - Existing `## Default Theme`, `## Preset Themes`, and `## Syntax Highlighting` sections in `THEMES.md` stay intact.

Drops:
  - base-less `theme.ron` UI command-bar nag banner (`D37` / `D34` dropped; `TASK-0140` closes without UI banner).

Tests:
  - Verified via `POST_GATE` doc markers for all 10 role keys, non-rewriting statement, and workspace test suite.

[POST_GATE]
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && grep -q 'Semantic Roles' THEMES.md && grep -q 'never writes or modifies' THEMES.md && grep -q '`selection`' THEMES.md

[HALT_INVARIANT]
Halt immediately after POST_GATE exits 0 and report verification status.
```

---

## Phase 1: Parallel Subagent Component Audit (completed)

STEP 1A was completed by Gemini; findings are in `AUDIT_REPORT.md`. It has no step block (nothing to execute).
