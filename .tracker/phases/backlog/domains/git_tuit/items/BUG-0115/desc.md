## Problem Description
Phase 21 review F2 (src/ui/style.rs:57-75, 789-803): deserialize_lenient_option uses #[serde(untagged)] enum LenientOption<T>, which silently parses () as None, accepts unquoted bare identifiers like (base: amber) as strings, and replaces inner ratatui Color parse errors with generic 'data did not match any variant of untagged enum LenientOption'. Replace with ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME) and add regression tests.

## Reproduction Steps
1. Inspect `crates/git_tuit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/git_tuit`
