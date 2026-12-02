# Phase 16 review

Range: `95c502b6f025b4cb90db93073e5e8998bc29f183..520722a10ab03cbdd6088314806bdc082d45e2e9` (`95c502b6..520722a1`)

## Independent pass

No findings (0 regressions, 0 new defects, 0 old bugs, 0 test defects).

### Traced
- `.github/FUNDING.yml`, `.github/stale.yml` (deleted): verified zero remaining references in repository files.
- `.github/workflows/ci.yml`: verified YAML syntax; checked `--locked` on `Run clippy` (passes locally), `./target/release/gitui --version` smoke check (verified `--version` behavior in `build.rs` and debug binary), `--workspace` on `build-linux-musl` `Build Debug` (aligns feature unification with `Run tests` and `Makefile`), and `dtolnay/rust-toolchain@master` with `toolchain: "1.99.1"` in `linting` (matches `rust-toolchain.toml` and `build` job usage).
- `.github/workflows/cd.yml`: verified YAML syntax; checked `cargo test --workspace --target x86_64-unknown-linux-musl --locked` ordering after musl target and `musl-tools`/`gpgsm` installation, and verified `make release-linux-musl` leaves `./target/x86_64-unknown-linux-musl/release/gitui` in place for `--version` and outputs `./release/gitui-linux-x86_64.tar.gz`.
- `Makefile`: verified `make -n` output for `check`, `build-linux-musl-debug`, `build-linux-musl-release`, `release-linux-musl`, and `test-linux-musl`; verified `clippy` target (`cargo clippy --workspace --all-targets --locked -- -D warnings`) passes locally.
- `tombi.toml`: verified TOML syntax (`tomllib`), key ordering (`[files]` before `[format.rules]`), and `files.exclude` schema against `tombi-toml/tombi` `v0.9.0` (`crates/tombi-config/src/lib.rs`); confirmed `.orrery/**` and `.tracker/**` are the only hidden directories containing `.toml` files.
- `Cargo.lock`: verified lockfile stays at `version = 4`; verified `url 2.5.9`, `idna 1.1.0`, `form_urlencoded 1.2.3`, and `percent-encoding 2.3.2` all declare `rust-version <= 1.63` (compatible with MSRV `1.88`) and that `url`'s new `serde` lockfile edge comes from weak optional feature `serde?/std`; verified `cargo deny --offline check` passes (`advisories ok, bans ok, licenses ok, sources ok`).
- `src/tabs/status.rs`: traced `drain_pending`, `t7j_focus_leaves_only_loaded_empty_diff`, `Status::switch_focus`, `Status::update_diff`, `Status::request_diff`, `Status::can_focus_diff`, `AsyncDiff::request`, `DiffComponent::is_empty`/`clear`/`update`, and sibling test `t8l_loading_diff_focusable`. Confirmed the previous race (starting an async diff during `switch_focus(Stage|WorkDir)` before `switch_focus(Diff)`) is eliminated, all assertions guard real behavior, `drain_pending` now fails on timeout instead of silently continuing, and `t7j_focus_leaves_only_loaded_empty_diff` passed 30/30 consecutive runs.
- Verified `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` pass locally; verified no sensitive data was introduced in any changed file.

### Not checked
- Live GitHub Actions workflow execution (`ci.yml`, `cd.yml`).
- `x86_64-unknown-linux-musl` compilation and test execution (`x86_64-unknown-linux-musl` rustup target and `musl-tools` are not installed on this host).
- Rust `1.88` MSRV compilation (`1.88` toolchain is not installed on this host; checked via crate `Cargo.toml` metadata only).
- `tombi format --check` execution (`tombi` `0.9.0` is not installed on this host; checked via `tombi-toml/tombi` `v0.9.0` config schema and manual inspection).
- Online `cargo deny check` advisory database update (sandbox has no network; verified with `cargo deny --offline check`).
- Two pre-existing tests blocked by sandbox constraints: `asyncgit::sync::submodules::tests::test_smoke` (requires network access to `github.com`) and `keys::key_config::tests::test_symbolic_links` (requires write access to `~/.config/gitui`).

<!-- SEALED: Independent pass locked -->

## Contract pass

All five Phase 16 steps (`STEP 16A`–`STEP 16E`, tasks `TASK-0147`–`TASK-0151`) landed cleanly with zero deferrals, zero amendments, and zero scope deviations:

- **STEP 16A (`TASK-0147`, `8f456616`):** Met all `Contract & Behavior` and `Must still work` requirements. `tombi.toml` only; `[files].exclude = [".orrery/**", ".tracker/**"]` placed before `[format.rules]` (`line-width = 220`); LF + trailing newline verified; `tomllib` assertion passes.
- **STEP 16B (`TASK-0148`, `31b0c718`):** Met all `Contract & Behavior` and `Must still work` requirements. Only `src/tabs/status.rs` `mod tests` modified; `t7j_focus_leaves_only_loaded_empty_diff` race eliminated for both `Stage` and `WorkDir`, testing both loaded-empty and cleared-while-pending transitions; `drain_pending` asserts `!status.anything_pending()` on exit; 30/30 consecutive runs pass. Advances and resolves `BUG-0076`.
- **STEP 16C (`TASK-0149`, `230e8ca0`):** Met all `Contract & Behavior` and `Must still work` requirements. Minimal `Cargo.lock` update (`url` `2.5.4` -> `2.5.9`, `form_urlencoded` `1.2.3`, `idna` `1.1.0`, `percent-encoding` `2.3.2`); single `url` entry; `cargo metadata --locked` confirms zero packages with `rust_version > 1.88`; `cargo deny --offline check` exits `0`.
- **STEP 16D (`TASK-0150`, `04e80763`):** Met all `Contract & Behavior` and `Must still work` requirements. `.github/workflows/ci.yml`, `.github/workflows/cd.yml`, and `Makefile` match all locked, musl, smoke-test, and `dtolnay/rust-toolchain@master` (`toolchain: "1.99.1"`) specs; YAML, LF + trailing newline, `make -n`, and exact grep checks pass.
- **STEP 16E (`TASK-0151`, `f2b57dc5`):** Met all `Contract & Behavior` and `Must still work` requirements. `.github/FUNDING.yml` and `.github/stale.yml` deleted; all other `.github/` files preserved.

### Independent finding origins
- None (0 independent findings).

### Items ready to close on approval
- `BUG-0076` — resolved by `STEP 16B` (`31b0c718`).

## Handoff

- **Verdict:** PASS — Phase 16 (`95c502b6..520722a1`) complete with 0 findings, 0 deferrals, and 0 amendments.
- **New items filed:** none.
- **Closed on approval:** `BUG-0076` (`31b0c718`, deterministic `t7j_focus_leaves_only_loaded_empty_diff`).
- **Deferred steps to re-split:** none.
- **Unchecked host/remote gates:** live GitHub Actions (`ci.yml`/`cd.yml`), `x86_64-unknown-linux-musl` target build/test, Rust `1.88` compiler run, `tombi format --check` binary execution (all verified statically/via metadata), and online `cargo deny` DB refresh.
- **Decisions for user:** confirm `approved` to close `BUG-0076` and commit review; optionally push to run live GitHub Actions CI before starting Phase 17 (Application security hardening) in a fresh Hydrogen `phase-plan` session.
