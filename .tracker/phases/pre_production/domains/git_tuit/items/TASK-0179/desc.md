## Problem Description
STEP 21A spec gap: `t21a_nested_spans_layer_outer_fg_and_inner_modifiers_in_linearithmic_time` (a) requires highlighting Markdown `"# *Hello* world\n"` and asserting that the emphasized span has `Modifier::ITALIC` plus heading style, vs `arborium-markdown 2.18.2` only parses block-level Markdown (`queries/highlights.scm` only captures `(atx_heading (inline) @text.title)` and `queries/injections.scm` has no `markdown_inline` injection; `arborium 2.18.2` has no `lang-markdown-inline` feature), so `"# *Hello* world\n"` never emits an emphasis/italic span. Location: `src/ui/syntax_text.rs:766`.
Suggested fix: amend test (a) to pass nested `ArboriumSpan`s (`"text.title"` + `"text.emphasis"`) through `resolve_spans` and `build_syntax_line` with `resolve_theme("one-dark")` (where `text.title` has `fg` + `bold` and `text.emphasis` is modifier-only `italic`), or use a grammar bundled in `arborium 2.18.2` that emits nested modifier-only spans.
Lapse: L4 other
Kind: scope-lapse
Found during: STEP 21A (Neon)

## Reproduction Steps
n/a (spec gap)

## Fix Log & Agent Notes
