# Phase 21 review

Range: `c0564680178edd9b86b179b6ddcbbe2c5045d7ec..c68f6f636efe8b68338e2975a937ed42e026966b`

## Independent pass

Changed code/doc files inspected in full: `src/ui/style.rs`, `src/ui/syntax_text.rs`, `THEMES.md`.

### Findings

1. **`src/ui/syntax_text.rs:157-161, 307-311, 325-329, 386-390`** — `regression`
   - **Trigger:** Rendering a plain-text / unrecognized-extension file (e.g. `README`, `notes.txt`) or uncaptured code segments in `SyntaxTextComponent` / `BlameFilePopup` while using `Theme::classic()` (default when `COLORTERM` is unset or `(base: Some("classic"))` on a light-background terminal per `THEMES.md:6`) without explicitly overriding `syntax` from its default `"one-dark"`.
   - **Effect:** At launch (`c056468`), uncaptured spans and plain-text lines emitted `Style::default()` (`fg: None`), inheriting the terminal's default foreground color and emitting no 24-bit RGB escape sequences for plain text. Now `theme_base_style` unconditionally applies `one-dark`'s `foreground` (`Color::Rgb(171, 178, 191)` / `#ABB2BF`, light gray) to every uncaptured segment and every plain-text line, washing out plain text on light-background terminals using `(base: Some("classic"))` and emitting 24-bit RGB foregrounds on non-truecolor terminals.

2. **`src/ui/style.rs:57-75, 789-803`** — `regression`
   - **Trigger:** Loading a `theme.ron` containing malformed unit values (e.g. `(base: ())` or `(selected_tab: ())`), unquoted bare identifiers (e.g. `(base: amber)` or `(line_break: foo)`), or an invalid color string (e.g. `(primary: "not-a-color")`).
   - **Effect:** `deserialize_lenient_option` uses `#[serde(untagged)] enum LenientOption<T> { Option(Option<T>), Bare(T) }`, which routes parsing through `ron`'s `deserialize_any` + `serde::Content`:
     - `()` buffers as `Content::Unit`, which `ContentDeserializer::deserialize_option` passes to `OptionVisitor::visit_unit` -> `Ok(None)`, silently treating `(base: ())` as a valid baseless file (emitting the baseless notice instead of a parse error) and silently ignoring `(selected_tab: ())`, whereas at launch both failed parsing.
     - Bare unit identifiers trigger `ron`'s `is_serde_content` branch (`ron-0.12.3/src/de/mod.rs:210-213`) and deserialize as strings via `visit_str`, silently accepting unquoted identifiers such as `(base: amber)` or `(line_break: foo)`.
     - Because `ContentDeserializer::deserialize_option` already delegates non-option values to `visit_some`, `LenientOption::Bare(T)` only runs after `Option(Option<T>)` fails and replaces inner diagnostics (e.g. `Failed to parse Colors`) with `"data did not match any variant of untagged enum LenientOption"` in `log::error!` at `src/ui/style.rs:800`.
     - Using `ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)` avoids `#[serde(untagged)]` and eliminates all three issues.

3. **`src/ui/style.rs:705-723, 1794-1885`** — `test defect`
   - **Trigger:** Semantic role keys (`bright`, `rule`, `selection`, `dim`) combined with `base: "classic"` or omitted `base` in `apply_classic_patch`.
   - **Effect:** Both new semantic-role tests (`t21c_semantic_roles_populate_mapped_fields_in_both_some_and_bare_forms` and `t21c_explicit_per_field_key_overrides_semantic_role`) exclusively use `base: "amber"`. The new classic-base role guard branches in `apply_classic_patch` (`roles.bright.is_some()` suppressing `scroll_thumb_fg = selection_bg`, `roles.rule.is_some()` suppressing `rule_fg = disabled_fg`, and `roles.selection` / `roles.dim` driving those fallbacks when unset) have zero test coverage.

4. **`src/ui/style.rs:1458, 1698-1731`** — `test defect`
   - **Trigger:** Reading `t15e_rule_fg_from_theme` (`// Edge case f: old-format conversion`) and `t14a_old_format_with_base_text_converts`.
   - **Effect:** After removing `save_patch` / auto-rewrite, `t15e_rule_fg_from_theme` lines 1698-1731 still claim to test old-format conversion (`let rewritten = fs::read_to_string(...)`), passing only because `ThemePatchFile` now parses bare fields directly, without asserting that the file contents stayed unmodified. `t14a_old_format_with_base_text_converts` was updated to assert `after == original` but keeps its stale `_converts` name.

### Verified clean
- `src/ui/syntax_text.rs:230-393`: Sweep-line `build_syntax_line` event ordering (`false < true`), unique `BTreeSet` keys `(Reverse(len), pattern_index, idx)`, modifier refcounting (`[usize; 16]`), adjacent segment coalescing, multi-line clipping, and trailing `base_style` emission.
- `src/ui/style.rs:291-355` & `THEMES.md:26-40`: All 28 color fields in `Theme` map 1:1 to the 10 semantic roles, matching `Theme::default()` amber constants and `THEMES.md` table; all 3 non-color fields (`use_selection_fg`, `line_break`, `syntax`) remain per-field only.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass cleanly; all 41 `style` / `syntax_text` tests and 340/341 `gitui` crate tests pass.
- Sensitive data scan across all changed files: clean.

### Not checked
- Live interactive TUI rendering on dark, light, and non-truecolor terminals across all 33 built-in `arborium-theme` themes.
- Two pre-existing sandbox-blocked tests unrelated to Phase 21: `asyncgit::sync::submodules::tests::test_smoke` (requires DNS access to `github.com`) and `gitui::keys::key_config::tests::test_symbolic_links` (requires write access to `~/.config/gitui`).

<!-- SEALED: Independent pass locked -->

## Contract pass

### Step-by-step verification
- **STEP 21A (`TASK-0175`, `src/ui/syntax_text.rs`, `/boost`, restaged 1x):**
  - Contract met: `theme_base_style` derives base `Style` from `theme.foreground` and applies it to empty-active/uncaptured segments; `build_syntax_line` uses an `O(M log M)` sorted boundary sweep with `BTreeSet` fg precedence and `[usize; 16]` modifier refcounting plus adjacent-segment coalescing; both `t21a_*` tests pass; `Must still work` invariants preserved.
  - Deferral/restage: deferred once on `TASK-0179` (`arborium-markdown 2.18.2` lacks inline emphasis capture); restage `d86af691` amended test (a) to pass nested `ArboriumSpan`s (`"text.title"` + `"text.emphasis"`) through `resolve_spans` + `build_syntax_line`, after which `79cec1cb` landed cleanly.
- **STEP 21B (`TASK-0176`, `src/ui/style.rs`, `/goal`, restaged 1x):**
  - Contract met: unified `ThemePatchFile` replaces split `ThemePatchFile` + `OldThemeFile` with per-field `deserialize_lenient_option`; `Theme::save_patch` and all file-writing calls removed (`D33`); `t21b_*` tests pass; advances `BUG-0101`.
  - Deviation/caveat: `deserialize_lenient_option` uses `#[serde(untagged)]`, causing F2 (`()` -> `None`, bare idents -> strings, generic `LenientOption` parse-error logs).
- **STEP 21C (`TASK-0177`, `src/ui/style.rs`, `/goal`, restaged 1x):**
  - Contract met: all 10 semantic role keys (`canvas`, `panel`, `primary`, `bright`, `dim`, `rule`, `alert`, `add`, `delete`, `selection`) added with exact `D47` field mapping and strict base -> roles -> explicit per-field precedence; `D48` forbidden helpers omitted; both `t21c_*` tests pass.
  - Gap: neither `t21c_*` test exercises `base: "classic"` / baseless role interactions in `apply_classic_patch` (F3).
- **STEP 21D (`TASK-0178`, `THEMES.md`, `/goal`):**
  - Contract met: removed outdated auto-conversion and mandatory `Some(...)` claims; documented non-rewriting, free mixing of `Some(x)`/bare `x`, all 10 semantic roles with exact field table, example, and precedence; preserved existing sections and omitted UI banner (`D37`); advances `TASK-0140`.
- **Scope & `.rocket/` boundaries:** all changed files (`src/ui/syntax_text.rs`, `src/ui/style.rs`, `THEMES.md`) stayed inside `ALLOWED_FILES` and `.rocket/` component `git_tuit`. No `.phased/amendments/` files exist.

### Origin mapping (Independent pass findings)
- **F1 (`src/ui/syntax_text.rs:157-161, 307-311, 325-329, 386-390`):** Origin = `plan` (`STEP 21A` contracted applying `theme.foreground` unconditionally while `Theme::classic()` keeps `syntax: "one-dark"`). Retained as `regression` (not withdrawn or downgraded).
- **F2 (`src/ui/style.rs:57-75, 789-803`):** Origin = `coder` (used `#[serde(untagged)] enum LenientOption<T>` instead of `ron::Options` with `Extensions::IMPLICIT_SOME`).
- **F3 (`src/ui/style.rs:705-723, 1794-1885`):** Origin = `plan` (`STEP 21C` test spec only covered `base: "amber"`).
- **F4 (`src/ui/style.rs:1458, 1698-1731`):** Origin = `coder` (left stale conversion comment/names when removing `save_patch` in `STEP 21B`).

## Finding Triage Cards

Duplicate check against `neb list --json` (read-only): zero existing items match F1–F4.

### F1 — Classic light/non-truecolor terminals get dark-theme RGB foreground (`#ABB2BF`) on plain text & uncaptured code
- **Class:** `regression`
- **Origin:** `plan`
- **Location:** `git_tuit` (`src/ui/syntax_text.rs:157-161, 307-311, 325-329, 386-390`)
- **Impact:** Runtime visual regression on light-background terminals using `(base: Some("classic"))` (low-contrast light gray `#ABB2BF` on light canvas for plain-text files and uncaptured code) and on non-truecolor terminals (`COLORTERM` unset, emitting 24-bit RGB escape codes on plain text). Dark-terminal amber CRT users are unaffected (improved readability).
- **Fix sketch:** Either gate `theme_base_style` / plain-text styling (e.g. leave `Style::default()` when no language is detected or when `canvas_bg == Color::Reset` / classic default), or pair `Theme::classic()` with terminal-default base fg. Blast radius: `src/ui/syntax_text.rs` (+ optionally `src/ui/style.rs`, `src/components/syntax_text.rs`, `src/popups/blame_file.rs` if threading a flag).
- **Recommended disposition:** `[backlog]` — real regression on classic light/non-truecolor terminals, but does not block Phase 22 amber chrome migrations; see Decision Brief below if classic light-terminal fidelity should be fixed first.

### F2 — `deserialize_lenient_option` `#[serde(untagged)]` accepts `()` as `None`, accepts unquoted idents as strings, and obscures parse error logs
- **Class:** `regression`
- **Origin:** `coder`
- **Location:** `git_tuit` (`src/ui/style.rs:57-75, 789-803`)
- **Impact:** Runtime edge-case regression on malformed `theme.ron` files only: `(base: ())` silently loads classic with baseless notice instead of parse error, `(selected_tab: ())` is silently ignored, unquoted bare identifiers like `(base: amber)` parse as strings, and invalid color values log generic `"data did not match any variant of untagged enum LenientOption"` instead of `"Failed to parse Colors"`. Valid `theme.ron` files are unaffected.
- **Fix sketch:** Remove `deserialize_lenient_option` and per-field `deserialize_with` attributes, and parse `ThemePatchFile` via `ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME).from_str(&content)` plus regression unit tests. Blast radius: `src/ui/style.rs` (1 file).
- **Recommended disposition:** `[backlog]` — low-severity malformed-input / log-clarity issue; clean 1-file simplification that does not block Phase 22.

### F3 — Classic-base semantic role interactions in `apply_classic_patch` have zero test coverage
- **Class:** `test defect`
- **Origin:** `plan`
- **Location:** `git_tuit` (`src/ui/style.rs:705-723, 1794-1885`)
- **Impact:** `synthetic/test-only` — code inspection verified `roles.bright.is_some()` and `roles.rule.is_some()` guard logic is correct, but regressions in classic-base role fallbacks (`scroll_thumb_fg`, `rule_fg`) would go undetected by CI.
- **Fix sketch:** Add a unit test in `src/ui/style.rs` `mod tests` exercising `base: "classic"` and baseless `theme.ron` with `bright`, `rule`, `selection`, `dim`, and explicit per-field overrides. Blast radius: `src/ui/style.rs` (tests only).
- **Recommended disposition:** `[backlog]` — low-priority test coverage gap; pairs naturally with F2 in `src/ui/style.rs`.

### F4 — Stale conversion test comments/names remain after `save_patch` removal
- **Class:** `test defect`
- **Origin:** `coder`
- **Location:** `git_tuit` (`src/ui/style.rs:1458, 1698-1731`)
- **Impact:** `synthetic/test-only` — `t15e_rule_fg_from_theme` still labels lines 1698–1731 `// Edge case f: old-format conversion` with `let rewritten = ...`, and `t14a_old_format_with_base_text_converts` keeps `_converts` in its name; non-rewriting is already asserted by `t21b_*` and `t14a_*`.
- **Fix sketch:** Rename `t14a_old_format_with_base_text_converts` and update the comment/assertion in `t15e_rule_fg_from_theme`. Blast radius: `src/ui/style.rs` (tests only).
- **Recommended disposition:** `[drop]` — cosmetic naming/comment staleness with zero runtime or coverage risk.

### Proposed `Advances:` closures (post-approval)
- **`BUG-0101`** (`pre_production` / `git_tuit`): resolved by `STEP 21B` (`67c6cf9b`) + `STEP 21D` (`75451d5a`) — mixed `Some(x)` and bare `x` fields now parse cleanly per field and are documented in `THEMES.md`.
- **`TASK-0140`** (`pre_production` / `git_tuit`): resolved by Phase 15 (`load_with_notice` + `t15b_notice_only_without_base`), `D37` (UI banner dropped), and `STEP 21D` (`75451d5a`, `THEMES.md`).
- **`TASK-0179`** (`pre_production` / `git_tuit`): scope-lapse item from STEP 21A already resolved by restage `d86af691` and landing `79cec1cb`.

## Handoff

- **Verdict:** PASS (`STEP 21A`–`21D`, `c056468..c68f6f6`). All contracts, `.rocket/` (`git_tuit`) boundaries, `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, and `style`/`syntax_text` tests pass.
- **Next-phase items filed:** none.
- **Backlog items filed (`backlog`/`git_tuit`, `pending`):**
  - `BUG-0114` (`medium`): avoid applying `one-dark` RGB foreground (`#ABB2BF`) to plain text / uncaptured code under `Theme::classic()` (light / non-truecolor terminals).
  - `BUG-0115` (`low`): replace `#[serde(untagged)]` `LenientOption` with `ron::Options` `Extensions::IMPLICIT_SOME` in `src/ui/style.rs`.
  - `TASK-0180` (`low`): add classic-base / baseless semantic role unit tests for `Theme::apply_classic_patch`.
- **Closed items:** `BUG-0101`, `TASK-0140`, `TASK-0179`.
- **Deferred steps to re-split:** none (21A/21B/21C deferrals were restaged in `d86af691` and landed cleanly).
- **Ready for Phase 22:** proceed to remaining amber CRT chrome migrations (`FEAT-0003` helpers deferred by `D48`, `FEAT-0005`, `TASK-0008`, `TASK-0009`, `TASK-0010`).
