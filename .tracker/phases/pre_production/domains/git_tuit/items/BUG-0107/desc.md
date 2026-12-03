## Problem Description
src/popups/externaleditor.rs:216-369 — next_shell_word only splits on whitespace and ignores unquoted shell operators (; & |), command substitutions ($(...) / backticks), and leading PATH= overrides. Inputs like 'FOO=1;./fake_editor vi', 'FOO=$(./fake_editor) vi', '~/bin/nvim;./fake_editor', and 'PATH=.:/usr/bin fake_editor' pass validate_editor_command and execute work_dir/fake_editor under sh -c (regression from 61a6d0f7 where they were rejected); 'FOO=1;vi' also fails as no executable. Stop/reject unquoted shell operators and command substitutions in leading tokens and reject/sanitize PATH= overrides in env prefixes.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
