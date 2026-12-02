## Problem Description
src/popups/externaleditor.rs:171-224 — extract_editor_executable grabs only the first whitespace token and validate_editor_executable rejects any non-absolute token containing / or \. This regresses common Unix EDITOR/GIT_EDITOR values like ~/.local/bin/nvim, ~/bin/editor, and env-prefixed commands like XDG_CONFIG_HOME=/home/user/.config nvim or VIMRUNTIME=/opt/vim vim. Conversely, env-prefixed relative commands like FOO=1 ./fake_editor bypass validation because only the first token is checked.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
