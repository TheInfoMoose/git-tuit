## Problem Description
Phase 21 review F1 (src/ui/syntax_text.rs:157-161, 307-311, 325-329, 386-390): theme_base_style unconditionally applies one-dark foreground (#ABB2BF, RGB) to uncaptured code and plain-text/unrecognized files even when Theme::classic() is active (light terminals with base: Some("classic") or non-truecolor terminals without COLORTERM). Gate base foreground or use terminal-default fg for plain text / classic base.

## Reproduction Steps
1. Inspect `crates/git_tuit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `crates/git_tuit`
