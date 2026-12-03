## Problem Description
STEP 19C spec gap: POST_GATE runs `cargo clippy --workspace --all-targets -- -D warnings`, which fails on `src/components/utils/emoji.rs:4:24` (`clippy::non_std_lazy_statics`, denied by `clippy::pedantic` on rustc 1.99.1) because `EMOJI_REPLACER` uses `once_cell::sync::Lazy` instead of `std::sync::LazyLock`. `src/components/utils/emoji.rs` is outside STEP 19C's ALLOWED_FILES. Location: `src/components/utils/emoji.rs:4`.
Lapse: L2 file outside ALLOWED_FILES
Kind: scope-lapse
Found during: STEP 19C (Neon)

## Reproduction Steps
1. `cargo clippy --workspace --all-targets -- -D warnings`
2. Observe: `error: this type has been superseded by LazyLock in the standard library` at `src/components/utils/emoji.rs:4:24`

## Fix Log & Agent Notes
