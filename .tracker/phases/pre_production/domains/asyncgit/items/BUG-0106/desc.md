## Problem Description
asyncgit/src/sync/config.rs:120-125 and src/popups/externaleditor.rs:69 — get_global_config_string uses git2::Config::open_default(), which has no repository context and therefore ignores [includeIf "gitdir:..."] sections in ~/.gitconfig. Users who set core.editor via global includeIf gitdir rules now fall through to VISUAL/EDITOR/vi.

## Reproduction Steps
1. Inspect `asyncgit`.
2. Run tests to verify behavior.

## Fix Log & Agent Notes
- Target scope path: `asyncgit`
