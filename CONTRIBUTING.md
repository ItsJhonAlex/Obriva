# Contributing to Obriva

Thanks for your interest in Obriva! Bug reports, ideas, documentation improvements, and pull requests are all welcome.

By participating in this project you agree to keep discussions respectful and constructive.

## Table of contents

- [Prerequisites](#prerequisites)
- [Getting started](#getting-started)
- [Development commands](#development-commands)
- [Workspace layout and crate boundaries](#workspace-layout-and-crate-boundaries)
- [Project rules](#project-rules)
- [Code style](#code-style)
- [Commits and pull requests](#commits-and-pull-requests)
- [Releases and the rustyfiles add-on list](#releases-and-the-rustyfiles-add-on-list)
- [Reporting bugs and requesting features](#reporting-bugs-and-requesting-features)

## Prerequisites

- **Rust:** a stable toolchain with support for **edition 2024** and `File::try_lock` (Rust 1.89 or newer). Install it with [rustup](https://rustup.rs/).
- **Components:** `rustfmt` and `clippy`:

  ```bash
  rustup component add rustfmt clippy
  ```

- **Platform:** Obriva targets **Windows x64**. The domain, storage, and UI-state crates are portable Rust, but the desktop shell uses Windows APIs for window materials (Mica, Acrylic), the system theme, and the embedded icon. Build on Windows with the MSVC toolchain (`x86_64-pc-windows-msvc`) for the full experience.
- **Git**, and optionally the [GitHub CLI](https://cli.github.com/) for releases and pull requests.
- **SQLite** does not need to be installed: `rusqlite` is built with the `bundled` feature.

## Getting started

1. Fork [ItsJhonAlex/Obriva](https://github.com/ItsJhonAlex/Obriva) and clone your fork:

   ```bash
   git clone https://github.com/<your-username>/Obriva.git
   cd Obriva
   ```

2. Create a branch for your change:

   ```bash
   git checkout -b feat/short-description
   ```

3. Build and run the desktop app:

   ```bash
   cargo run -p desktop-ui
   ```

The Cargo package is `desktop-ui`, and the binary it builds is `obriva` (`obriva.exe` on Windows).

## Development commands

| Command | Purpose |
| --- | --- |
| `cargo check --workspace` | Fast compile check of every crate |
| `cargo test --workspace` | Run all unit tests |
| `cargo clippy --workspace --all-targets` | Lint the workspace, including tests |
| `cargo fmt --all` | Format the code |
| `cargo run -p desktop-ui` | Run Obriva in debug mode (keeps a console) |
| `cargo build --profile fast -p desktop-ui` | Optimized build without LTO, with incremental compilation |
| `cargo build --release -p desktop-ui` | Full release build → `target/release/obriva.exe` |
| `cargo run -p desktop-ui -- --mcp` | Run the MCP server over stdin and stdout |

Build profiles:

- `dev`: `debug = "line-tables-only"`, dependencies compiled with `opt-level = 2`.
- `fast`: inherits `release`, without LTO, with more codegen units and incremental compilation.
- `release`: `opt-level = 3`, thin LTO, `panic = "abort"`, stripped symbols.

Before opening a pull request, make sure these pass:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

## Workspace layout and crate boundaries

Obriva is split into focused crates so that domain logic, storage, and UI stay independent.

| Crate | Path | What belongs here |
| --- | --- | --- |
| `taskflow-core` | `crates/taskflow-core` | **Domain logic.** Spaces (`entorno`), projects (`proyecto`), tasks (`tarea`), appointments (`cita`), Kanban columns, Agenda/Calendar queries, recurrence, and the `Workspace` with its validation rules. Pure Rust: no SQLite, no `iced`. |
| `taskflow-store` | `crates/taskflow-store` | **Persistence.** SQLite schema, migrations, loading and saving the workspace, UI preferences, database path resolution, and the TaskFlow → Obriva data migration. |
| `taskflow-ui` | `crates/taskflow-ui` | **Framework-independent UI state.** Sidebar state and placement, menu positioning, Kanban drag-and-drop logic, Agenda/Calendar state, undo history, and keyboard shortcut mapping. No `iced`. |
| `desktop-ui` | `crates/desktop-ui` | **Desktop shell.** The `iced` 0.14 application that produces `obriva`: messages, views, dialogs, persistence scheduling, settings, JSON backups, CLI parsing, window icon, Windows materials, and the live rustyfiles `look.json` integration. |
| `mcp-server` | `crates/mcp-server` | **MCP entry point.** Currently a scaffold that links `taskflow-core` and `taskflow-store`; future MCP tools belong here. |

Dependencies flow inward: `desktop-ui` and `mcp-server` depend on the library crates, and `taskflow-core` depends on nothing else in the workspace.

## Project rules

- Business rules live in `taskflow-core`. Do not put domain logic in `desktop-ui`.
- Pure UI state lives in `taskflow-ui`. `desktop-ui` translates `iced` events and draws.
- SQLite access and migrations live in `taskflow-store`. Never open the database from `taskflow-core`.
- Avoid unnecessary blocking I/O in the UI `update()` path. Persist only when the workspace or UI preferences actually change. Keep settings, backup, and `look.json` disk work off that path.
- Keep existing behaviour intact: keyboard shortcuts, the checklist, Kanban drag-and-drop, Agenda, Calendar, appointments, and the SQLite schema (add migrations rather than breaking existing databases).
- Desktop UI tests must keep persistence disabled so they never write the real `%APPDATA%\Obriva` database.
- UI text follows `look.json` and must be provided in both **English** and **Spanish**. The window title is **Obriva**.
- Obriva must stay local-first: do not add network requests, telemetry, or OS integration such as Run keys or scheduled tasks.

## Code style

- Format with `rustfmt` using the default settings.
- Keep `clippy` clean for the whole workspace.
- Prefer small, focused modules and descriptive names.
- Add or update unit tests for domain rules, persistence, CLI parsing, and shortcut behaviour when you change them.
- Keep comments for the *why*, not the *what*.

## Commits and pull requests

- Use clear commit messages, ideally in [Conventional Commits](https://www.conventionalcommits.org/) style, for example:
  - `feat: add calendar view`
  - `fix(windows): hide console in release builds`
  - `docs: expand installation guide`
- Keep each pull request focused on one change.
- In the pull request description, explain **what** changed and **why**, and mention any manual testing you did (for example, installing Obriva as a rustyfiles add-on).
- Include screenshots or short recordings for visible UI changes.
- Update `README.md` or other docs when behaviour, flags, or paths change.
- Make sure the checks listed above pass before requesting review.

## Releases and the rustyfiles add-on list

Releases are built by GitHub Actions (see [`.github/workflows/release.yml`](.github/workflows/release.yml)).

1. Make sure `main` is green and the changes you want to ship are merged.
2. Create and push a version tag:

   ```bash
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

3. The workflow runs on `windows-latest`, builds `obriva.exe` for `x86_64-pc-windows-msvc` with `cargo build --release --locked -p desktop-ui`, packages `obriva-windows-x64.zip` with `obriva.exe` at the zip root, and publishes a GitHub Release containing the zip and `assets/obriva.png`.
4. Copy the **SHA-256** and **size in bytes** printed in the workflow log or job summary.

rustyfiles controls add-on updates from its `addons.json`; add-ons must not update themselves. After each release, open a pull request against [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) following its [`docs/addons.md`](https://github.com/gelenmedya/rustyfiles/blob/main/docs/addons.md):

- **First listing:** title `Obriva joins the add-on list`.
- **Updates:** title `Obriva in the add-on list is X.Y.Z`, changing only `version`, `url`, `sha256`, and `size` in the Obriva entry.

Manifest entry template (replace the version, SHA-256, and size):

```json
{
  "id": "obriva",
  "name": "Obriva",
  "version": "X.Y.Z",
  "license": "MIT",
  "by": "community",
  "author": "ItsJhonAlex",
  "experimental": true,
  "source": "https://github.com/ItsJhonAlex/Obriva",
  "files": {
    "x64": {
      "url": "https://github.com/ItsJhonAlex/Obriva/releases/download/vX.Y.Z/obriva-windows-x64.zip",
      "sha256": "<64 hex digits>",
      "size": 1234567
    }
  },
  "uninstall": "--uninstall",
  "icon": "https://github.com/ItsJhonAlex/Obriva/releases/download/vX.Y.Z/obriva.png",
  "summary": "A local task workspace with spaces, projects, checklists, and Kanban boards."
}
```

To test the add-on locally before submitting, see [Testing the add-on locally](README.md#testing-the-add-on-locally) in the README.

## Reporting bugs and requesting features

- **Bugs and features:** open an issue on the [GitHub issue tracker](https://github.com/ItsJhonAlex/Obriva/issues). Include the Obriva version, your Windows version, steps to reproduce, and what you expected to happen.
- **Security issues:** do **not** open a public issue. Follow [SECURITY.md](SECURITY.md) instead.

Thank you for helping make Obriva better!
