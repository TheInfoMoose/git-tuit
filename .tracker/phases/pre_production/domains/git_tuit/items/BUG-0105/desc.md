## Problem Description
src/popups/externaleditor.rs:226-234,279-283 — When PATH is unset (None), sanitize_path returns empty OsString and which::which_in("sh", Some(""), work_dir) fails even when GIT_EDITOR/EDITOR is an absolute path (e.g. /usr/bin/vim). Previously Command::new("sh") relied on OS execvp default PATH (/bin:/usr/bin). Fall back to standard absolute system paths (e.g. /usr/bin:/bin) when raw_path is None.

## Reproduction Steps
1. Inspect `.`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `.`
