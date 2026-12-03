## Problem Description
Phase 19 review F2 (new defect): src/popups/externaleditor.rs:230-257 (consume_double_quoted) and 286-293,326-331 (next_shell_word) allow POSIX backslash-newline line continuations to bypass PATH=, double-quoted command substitution, and relative-executable checks (verified live vs /bin/sh: true "$\n(./fake_editor)", PA\nTH=. fake_editor, FO\nO=1 ./fake_editor execute ./fake_editor). Reject unquoted and double-quoted backslash-newline or normalize POSIX line continuations before tokenizing, and add run_editor regression tests.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
