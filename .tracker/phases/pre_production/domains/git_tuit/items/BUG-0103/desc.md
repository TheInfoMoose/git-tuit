## Problem Description
src/popups/externaleditor.rs:134,291,407 — run_editor_with_path (Unix) and non-Unix open_file_in_editor unconditionally pass -- before canonical_target, shifting the file path from $1 to $2. This breaks POSIX/Git $1 editor wrapper scripts (and forced test_run_editor_quoted_command to change from $1 to $2) as well as editors that do not treat -- as an option terminator (e.g. Windows notepad.exe/wordpad, Unix joe/mg). Because open_file_in_editor already canonicalizes the target path (always starting with / or \\?\, never -), unconditional -- provides no option-injection protection while breaking valid editors. Either omit -- for canonical paths or only guard relative dash-prefixed paths, and restore test_run_editor_quoted_command to assert $1.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
