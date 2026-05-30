# consult-fzf

Navigate projects, directories, and files from the terminal with [fzf](https://github.com/junegunn/fzf).

Source `consult.sh` to get six shell commands — `fj`, `cpj`, `cr`, `cbd`, `cg`, `cf`. Fuzzy lists for recents and projects, a directory browser with grep and find built in, and optional VS Code / Cursor integration.

## Features

- **Recent directories** (`fj`) — `cd` replacement. Navigate directories or jump back to places you have been to, sorted by frequency
- **Projects** (`cpj`) — pick a saved project by alias; roots are discovered automatically or added manually
- **Recent files** (`cr`) — reopen files you touched recently
- **Directory browser** (`cbd`) — explore a tree, toggle dotfiles, grep, find files, add projects, open in editor
- **Find files** (`cf`) — fuzzy-find under a directory (`rg --files`); at a **project root**, files you opened recently in that project are listed first
- **Interactive grep** (`cg`) — ripgrep with live reload; toggle to fzf filter mode

## Requirements

| Tool | Used for |
|------|----------|
| [Rust](https://rust.rust-lang.org/) | build the `consult` binary (installed with the shell setup below) |
| [fzf](https://github.com/junegunn/fzf) | interactive picker |
| [ripgrep](https://github.com/BurntSushi/ripgrep) (`rg`) | grep in `cg` / `cbd` |
| [bat](https://github.com/sharkdp/bat) | file previews |

## Install

```bash
git clone https://github.com/sunhs/consult-fzf.git
cd consult-fzf
cargo install --path .
```

`consult` goes to `~/.cargo/bin` (cargo default). Make sure that directory is on your `PATH`.

Then load the shell functions — pick one:

**A. Copy and source from `~/.local/bin`**

```bash
cp consult.sh ~/.local/bin/
```

Add to `~/.zshrc` or `~/.bashrc`:

```bash
source ~/.local/bin/consult.sh
```

**B. Source from the clone**

```bash
source /path/to/consult-fzf/consult.sh
```

Open a new shell, then run `fj` — fzf should appear.

## Quick start

```bash
fj              # recent directories
cpj             # saved projects
cr              # recent files
cbd             # browse current directory
cbd ~/code/foo  # browse a specific directory
```

**Typical flow:** `cpj` → ENTER to `cd` into a project, or TAB to **explore** it in `cbd`. Inside `cbd`, use Ctrl-g to grep or Ctrl-f to find files without leaving the browser.

`fj` also accepts a path (`fj ~/src`) or `cd -` style arguments (`fj -`, `fj -2`) as shortcuts.

## Commands

| Command | What it does |
|---------|----------------|
| `fj` | Recent directories |
| `cpj` | Saved projects |
| `cr` | Recent files |
| `cbd [dir]` | Directory browser (default: current directory) |
| `cg [dir]` | Interactive ripgrep (usually entered from `cbd`) |
| `cf [dir]` | Find files under a directory (usually entered from `cbd`) |

### Entry lists (`fj`, `cpj`, `cr`)

Pick a row, then:

| Command | ENTER | TAB |
|---------|-------|-----|
| `fj` | `cd` into directory | explore in `cbd` |
| `cpj` | `cd` into project | explore in `cbd` |
| `cr` | open file | — |

### Directory browser (`cbd`)

`cbd` keeps a **current directory** and lets you move through the tree.

**On a listed item** (file or subdirectory):

| Key | Action |
|-----|--------|
| ENTER | `cd` into directory, or open file |
| TAB | enter subdirectory (stay in browser) |

**On the current directory** (not tied to a row):

| Key | Action |
|-----|--------|
| Ctrl-u | go to parent |
| Ctrl-h | show / hide dotfiles |
| Ctrl-g | grep (`cg`) |
| Ctrl-f | find files (`cf`) |
| Ctrl-a | add current directory to projects (prompts for alias) |
| Ctrl-o | open current directory in VS Code / Cursor |

Inside **grep** (`cg`): Ctrl-t switches between ripgrep reload mode and fzf filter mode. Selecting a match opens the file at that line.

## Projects

Projects are directory roots you return to often. Two ways to add them:

1. **Automatic** — when you `cd` (via `fj` / `cpj` / `cbd`) or open a file, consult-fzf walks up from the path looking for markers (`.git`, `Cargo.toml`, `package.json`, …). If it finds a root and the path is not excluded, the project is saved. Your home directory and paths in `exclude_as_project` are skipped.
2. **Manual** — Ctrl-a inside `cbd` (prompts for an alias, defaulting to the directory name).

List and pick projects with `cpj`.

## Configuration

On first use, config and caches are created under the OS app-data directory:

| Platform | Config | Cache |
|----------|--------|-------|
| macOS | `~/Library/Application Support/consult-fzf/config.json` | `~/Library/Caches/consult-fzf/` |
| Linux | `~/.config/consult-fzf/config.json` | `~/.cache/consult-fzf/` |

Edit `config.json` to tune project discovery and list sizes:

```json
{
  "project_identifiers": [".git", "Cargo.toml", "package.json", "..."],
  "exclude_as_project": ["/", "/usr", "/tmp", "..."],
  "max_recent_dirs": 200,
  "max_projects": 100,
  "max_project_files": 100,
  "max_recent_files": 200
}
```

## VS Code / Cursor

When the integrated terminal sets `TERM_PROGRAM=vscode`:

- Without extra setup, files and folders open via `code -g` / `code -a`.
- For tighter integration (command palette, recent-file tracking from the editor), install the companion extension from the [`consult-fzf.code`](https://github.com/sunhs/consult-fzf.code) repository. It uses a canary file (`CF_VSCODE_CANARY_FILE`) so the shell can hand off `OPENFILE:` / `OPENDIR:` requests to the editor.

Outside the IDE, opening a file through `cr` / `cbd` / `cf` / `cg` also records it in recent files. Inside VS Code / Cursor, the extension listener handles that instead.

## Development

```bash
cargo build
cargo fmt && cargo clippy
```

Architecture, design constraints, and contributor notes: [AGENTS.md](AGENTS.md).

## License

See the repository license file when published.
