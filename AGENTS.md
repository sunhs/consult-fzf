This file provides project info and dev guidelines for coding agents (Copilot, Cursor, Codex, Opencode, etc.).

# Architecture

`consult-fzf` is a Rust CLI + shell (fzf) tool:

- **Rust**: config, caches, path normalization, project-root discovery, machine-friendly list output
- **Shell (fzf)**: interactive UI, previews, key bindings, mode switching, editor integration

**Data flow**: Rust prints candidates → shell pipes into fzf → fzf `become(...)` emits `action:target` → shell parses and executes.

Dependencies: `consult`, `fzf`, `rg`, `bat`.

# Core design principles

1. fzf is the UI center; Rust must not invoke fzf, rg, or bat
2. Rust normalizes paths (absolute + light cleanup) but does **not** canonicalize (preserve symlinks); see `src/consult/utils.rs::normalize_path`
3. Fuzzy matching belongs to fzf; Rust emits lists, shell decides actions
4. **Item actions** on entry lists: cd / explore / open only; grep/find are **dir env actions** (via `cg` / `cf`), not entry-list actions
5. Two ways to add projects: **automatic** via `add-recent-dir` / `add-recent-file`, and **manual** via `add-project` or dir-env Ctrl-a; auto-add skips `config.exclude_as_project` and home

# Interaction model

Four concepts govern shell UX:

| Concept | What it is | Commands |
|---------|------------|----------|
| **Entry list** | One-shot fzf over a Rust candidate list | `fj`, `cpj`, `cr` |
| **Item action** | Action on a selected row | `cd`, `explore`, `open` (entry list); `select`, `explore` (dir env listing) |
| **Dir env** | Stateful browse context anchored on `current_dir` | `cbd` or `explore` into a directory |
| **Dir env action** | Action in dir env — on **current dir**, not a listed item | `up`, `toggle_dotfiles`, `grep`, `find`, `add_project`, `open_dir` |

## Entry list → item action

| Command | Rust source | Keys | Item action | Effect |
|---------|-------------|------|-------------|--------|
| `fj` | `list-recent-dirs` | ENTER / TAB | `cd` / `explore` | cd + `add-recent-dir`; or `cbd <dir>` |
| `cpj` | `list-projects` (`alias:path`) | ENTER / TAB | `cd` / `explore` | cd to path + `add-recent-dir`; or `cbd <path>` |
| `cr` | `list-recent-files` | ENTER | `open` | open file; outside IDE also `add-recent-file` |

Protocol: fzf emits `cd:<path>`, `explore:<path>`, or raw path (cr).

## Dir env → action

`cbd` loops on `current_dir`; fzf writes `action:target` to a temp file for multi-step navigation.

**Item actions** (on a row in the ls listing):

| Key | Action | Effect |
|-----|--------|--------|
| ENTER | `select:<path>` | cd dir (+ `add-recent-dir`) or open file (+ `add-recent-file` outside IDE) |
| TAB | `explore:<path>` | set `current_dir` to subdirectory |

**Dir env actions** (on `current_dir`, not a listed item):

| Key | Action | Handler | Effect |
|-----|--------|---------|--------|
| Ctrl-u | `up:` | — | parent directory |
| Ctrl-h | `toggle_dotfiles:` | — | toggle dotfile visibility |
| Ctrl-g | `grep:` | `cg` | interactive ripgrep under `current_dir`; Ctrl-t toggles rg reload ↔ fzf filter; selection opens `file:line:col` |
| Ctrl-f | `find:` | `cf` | find files via `list-dir-files` (`rel\tabs`); ENTER opens absolute path (+ `add-recent-file` outside IDE) |
| Ctrl-a | `add_project:` | — | prompt alias, `add-project <current_dir>` |
| Ctrl-o | `open_dir:` | — | open dir in VS Code / Cursor (`TERM_PROGRAM=vscode`) |

`cg` / `cf` are shell handlers for dir env actions, not entry lists.

# Shell commands (aligned with `consult.sh`)

| Command | Concept | Purpose |
|---------|---------|---------|
| `fj` | entry list | recent directories; optional path/`cd -` shortcut |
| `cpj` | entry list | saved projects (`alias:path`) |
| `cr` | entry list | recent files |
| `cbd` | dir env | browse `current_dir` (default: pwd); ls loop with item + dir actions |
| `cg` | dir env action | grep under a directory (invoked by `grep:` in `cbd`) |
| `cf` | dir env action | find files under a directory (invoked by `find:` in `cbd`) |

Internal helpers (not user entry points): `_openfile`, `_opendir`, `_handle_cancel`.

# CLI commands (aligned with `src/main.rs`)

| Command | Purpose |
|---------|---------|
| `list-recent-dirs` | recent dirs, sorted by frequency |
| `add-recent-dir <path>` | record dir; try auto-add project |
| `list-projects` | projects as `alias:path` |
| `add-project <path> [--alias <name>]` | manual project add |
| `try-resolve-project-root <path>` | resolve root (stdout); non-zero on failure |
| `list-recent-files` | recent files |
| `add-recent-file <path>` | record file; try auto-add project + file cache |
| `list-dir-files <dir>` | files under dir as `rel\tabsabs` (for `cf`) |
| `clean-cache` | remove invalid cache entries |

# Change boundaries

- Do not move fzf/rg/bat into Rust; keep interaction in `consult.sh`
- Rust output: one candidate per line; `\t` for columns when needed
- Path handling: `normalize_path`; no canonicalize
- Entry lists only cd / explore / open; grep/find only from dir env

# Edit locations

| Area | Path |
|------|------|
| CLI entry, deps | `src/main.rs`, `Cargo.toml` |
| Commands | `src/commands/*` |
| Cache, config, discovery, paths | `src/consult/*` (`utils.rs::normalize_path`) |
| Shell UX, keys, parsing | `consult.sh` |
| IDE canary listener | sibling repo `consult-fzf.code` |

# Development

```bash
cargo build
cargo run -- list-projects
cargo fmt && cargo clippy   # when available
```

If CLI output format changes, update parsing in `consult.sh` (`cut -d:`, `--delimiter '\t'`, etc.).

**Pre-commit**: build succeeds; `consult --help` matches this file; key flows (`fj`, `cpj`, `cbd`, `cg`, `cf`, `cr`) work.

# VS Code / Cursor

When `TERM_PROGRAM=vscode`:

- `CF_VSCODE_CANARY_FILE` set → shell writes `OPENFILE:…` / `OPENDIR:…` / `CANCELLED` for extension listener
- Otherwise → `code -g` / `code -a` (Cursor: prefer `cursor` CLI or canary path)

Protocol string changes require updating the listener and this file.
