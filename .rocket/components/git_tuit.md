# gitui (`git_tuit`)

## Scope
Root crate (`package.name = "gitui"`, `Cargo.toml`) implementing the `gitui` terminal UI binary (`src/main.rs`, `src/app.rs`, `src/gitui.rs`, `src/tabs/*`, `src/components/*`, `src/popups/*`, `src/ui/*`) with `~/.config/gitui/` compatibility.

## Connections
- **Contains:** `asyncgit`, `filetreelist`, `git2_hooks`, `git2_testing`, `invalidstring`, `scopetime`
- **Depends on:** `asyncgit`, `filetreelist`, `scopetime`, `git2_testing` (dev)
