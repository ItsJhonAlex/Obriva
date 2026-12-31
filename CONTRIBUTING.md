# Contributing to Obriva

Thanks for your interest in Obriva! Bug reports, ideas, documentation improvements, and pull requests are all welcome.

By participating in this project you agree to keep discussions respectful and constructive.

## Table of contents

- [Prerequisites](#prerequisites)
- [Getting started](#getting-started)
- [Development commands](#development-commands)
- [Workspace layout and crate boundaries](#workspace-layout-and-crate-boundaries)
- [Project rules](#project-rules)
- [Working on the MCP server](#working-on-the-mcp-server)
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
| `taskflow-ops` | `crates/taskflow-ops` | **Assistant operations.** Request parameters, validation, query results, deletion summaries, and the confirmation code. `execute` applies one `Operation` to a copy of the `Workspace`. No SQLite, UI, or I/O. |
| `taskflow-store` | `crates/taskflow-store` | **Persistence.** SQLite schema, migrations, loading and saving the workspace, UI preferences, JSON backups and their rotation, and database path resolution. |
| `taskflow-ui` | `crates/taskflow-ui` | **Framework-independent UI state.** Sidebar state and placement, menu positioning, Kanban drag-and-drop logic, Agenda/Calendar state, undo history, keyboard shortcut mapping, which items the user is working on, and which release notes to show after an update. No `iced`. |
| `desktop-ui` | `crates/desktop-ui` | **Desktop shell.** The `iced` 0.14 application that produces `obriva`: messages, views, dialogs, persistence scheduling, settings, backup actions, CLI parsing, window icon, Windows materials, the live rustyfiles `look.json` integration, and handling assistant requests while the app is open. |
| `mcp-server` | `crates/mcp-server` | **MCP server.** A library that `obriva --mcp` starts: the tool table, the MCP protocol over stdio, the named pipe to the open app, database access while the app is closed, and shutdown on uninstall. |

Dependencies flow inward: `desktop-ui` depends on every library crate, including `mcp-server`, and `taskflow-core` depends on nothing else in the workspace. `taskflow-ops` depends only on `taskflow-core`.

## Project rules

- Business rules live in `taskflow-core`. Do not put domain logic in `desktop-ui`.
- Pure UI state lives in `taskflow-ui`. `desktop-ui` translates `iced` events and draws.
- SQLite access and migrations live in `taskflow-store`. Never open the database from `taskflow-core`.
- Avoid unnecessary blocking I/O in the UI `update()` path. Persist only when the workspace or UI preferences actually change. Keep settings, backup, and `look.json` disk work off that path.
- Keep existing behaviour intact: keyboard shortcuts, the checklist, Kanban drag-and-drop, Agenda, Calendar, appointments, and the SQLite schema (add migrations rather than breaking existing databases).
- Desktop UI tests must keep persistence disabled so they never write the real `%APPDATA%\Obriva` database. MCP server tests use a temporary folder.
- UI text follows `look.json` and must be provided in both **English** and **Spanish**. The window title is **Obriva**.
- Obriva must stay local-first: do not add network requests, telemetry, or OS integration such as Run keys or scheduled tasks.

## Working on the MCP server

Each call goes through `route::call` in `crates/mcp-server/src/route.rs`. It checks that access is on, then tries the open app over a named pipe (`update/remote.rs` in `desktop-ui`). If no app answers, `offline.rs` takes the instance lock and uses the database. Both paths run `taskflow_ops::execute`.

### Adding a tool

1. Add its parameters and an `Operation` variant in `crates/taskflow-ops/src/request.rs`. Update `reads` and `deletes` there, and `targets` in `target.rs`.
2. Implement it in `query.rs` or `change.rs`, using the rules in `taskflow-core`, and dispatch it from `execute` in `lib.rs`.
3. Add it to the table in `crates/mcp-server/src/tools.rs` with the same name. Its schema comes from the parameter type, so doc comments on fields become the descriptions the assistant reads.
4. Update the tests and the tool list in `README.md`.

Tool names, descriptions, and errors are in English. An error says what happened and what to do next.

### Rules

- Access stays off by default. Read it only through `mcp_server::is_allowed_by`, so the app and the server agree.
- Every assistant change goes through `taskflow_ops::execute`, which is where the confirmation for `delete_space` and `delete_project` lives.
- The confirmation code makes the assistant see what would be lost. It does not guarantee that the assistant asks the user, so never rely on it as a security check.
- Before saving the result of an operation that deletes, write a backup with `write_pre_delete_backup`. If that fails, do not delete.
- With the app closed, hold `acquire_instance_lock` for the whole call, queries included, and release it afterwards.
- Do not retry a change when the connection to the app was lost after sending it.
- The named pipe exists only while access is on, accepts only the current user, and rejects remote clients. Invalid input must return an error, because release builds use `panic = "abort"`. Raise `VERSION` in `channel/wire.rs` when the other side could misunderstand a message.
- If you add an editor or a draft in the UI, include it in `in_use()` in `update/remote.rs` so an assistant cannot overwrite it.
- In `--mcp` mode, stdout carries only the protocol. Write errors to stderr.
- Keep `rmcp` with `default-features = false` and the stdio transport only. Do not add HTTP transports or network ports.

### Trying it by hand

Use a temporary data folder so you do not touch your own tasks. In PowerShell:

```powershell
$env:APPDATA = Join-Path $env:TEMP "obriva-dev"
New-Item -ItemType Directory -Force (Join-Path $env:APPDATA "Obriva") | Out-Null
Set-Content -Encoding ascii (Join-Path $env:APPDATA "Obriva\settings.json") '{"mcp_access": true}'
cargo run -p desktop-ui
```

To connect an assistant to the same data, add `"env": { "APPDATA": "<that folder>" }` to its `obriva` entry. Check the change with Obriva closed, open, and in the tray.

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

1. Make sure `main` is green and the changes you want to ship are merged. Set the new `version` in `Cargo.toml` and describe it in both `CHANGELOG.md` and `CHANGELOG.es.md`.
2. Create and push a version tag:

   ```bash
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

3. The workflow runs on `windows-latest`, checks that the tag matches `Cargo.toml` and has notes in both changelogs, builds `obriva.exe` for `x86_64-pc-windows-msvc` with `cargo build --release --locked -p desktop-ui`, packages `obriva-windows-x64.zip` with `obriva.exe` at the zip root, writes `SHA256SUMS.txt`, and publishes a GitHub Release containing the notes from `CHANGELOG.md`, the zip, `assets/obriva.png`, and `SHA256SUMS.txt`.
4. A second job uploads the zip and `obriva.exe` to VirusTotal, starts a branch from `gelenmedya/rustyfiles` `main`, updates only `version`, `url`, `sha256`, `size`, and `icon` in the Obriva entry, and pushes `obriva-X.Y.Z` to `ItsJhonAlex/rustyfiles`. The job summary contains the pull request title `Obriva in the add-on list is X.Y.Z`, the release hash and size, and both VirusTotal links. Open that pull request yourself against [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles). The job does not open it. A prerelease tag skips this job.
5. The second job needs two repository secrets: `VIRUSTOTAL_API_KEY` and `RUSTYFILES_FORK_TOKEN` (a PAT that can push to the rustyfiles fork). If either secret is missing, the GitHub Release stays published and the second job fails.

A manual `workflow_dispatch` run builds and packages the zip without publishing a release and without running the rustyfiles job.

rustyfiles controls add-on updates from its `addons.json`; add-ons must not update themselves. After each release, open a pull request against [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) following its [`docs/addons.md`](https://github.com/gelenmedya/rustyfiles/blob/main/docs/addons.md):

- **First listing:** title `Obriva joins the add-on list`.
- **Updates:** title `Obriva in the add-on list is X.Y.Z`, changing only `version`, `url`, `sha256`, `size`, and `icon` in the Obriva entry.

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
  "summary": "A local planner for tasks, projects, Kanban boards, a calendar and appointments, with reminders."
}
```

To test the add-on locally before submitting, see [Testing the add-on locally](README.md#testing-the-add-on-locally) in the README.

### Changelog

Obriva embeds `CHANGELOG.md` (English) and `CHANGELOG.es.md` (Spanish) and shows them after an update. Write for users, and keep the same versions, groups, and number of notes in both files; a test checks this.

```markdown
## 0.2.0

### New features

- **Short title.** One or two sentences about the change.
```

The app understands `##` versions, `###` groups, `-` notes, a bold start, and backticks. Other Markdown is not rendered.

## Reporting bugs and requesting features

- **Bugs and features:** open an issue on the [GitHub issue tracker](https://github.com/ItsJhonAlex/Obriva/issues). Include the Obriva version, your Windows version, steps to reproduce, and what you expected to happen.
- **Security issues:** do **not** open a public issue. Follow [SECURITY.md](SECURITY.md) instead.

Thank you for helping make Obriva better!
