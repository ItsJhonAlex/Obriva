<div align="center">

<img src="assets/obriva.png" alt="Obriva logo" width="128" height="128">

# Obriva

**A local-first, native Rust workspace for spaces, projects, checklists, Kanban boards, Agenda, and Calendar.**

Built with [iced](https://iced.rs) 0.14 and SQLite · Designed as a community add-on for [rustyfiles](https://github.com/gelenmedya/rustyfiles)

[![Latest release](https://img.shields.io/github/v/release/ItsJhonAlex/Obriva?style=flat-square&label=release&color=29F7FF)](https://github.com/ItsJhonAlex/Obriva/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-edition%202024-orange?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![iced 0.14](https://img.shields.io/badge/iced-0.14-7C4DFF?style=flat-square)](https://iced.rs)
[![rustyfiles add-on](https://img.shields.io/badge/rustyfiles-community%20add--on-12343A?style=flat-square)](https://github.com/gelenmedya/rustyfiles)

[Overview](#overview) · [Highlights](#highlights) · [Installation](#installation) · [Usage](#usage) · [Data](#data--storage) · [Architecture](#architecture) · [Roadmap](#roadmap) · [Contributing](#contributing-security--license)

</div>

---

## Overview

Obriva is a lightweight desktop task workspace for Windows, written entirely in Rust. It organizes your work into **spaces**, **projects**, **checklists**, **Kanban boards**, **Agenda**, and a monthly **Calendar** with timed appointments, and keeps everything in a single local SQLite database. There is no account and no cloud sync. Closing the window leaves Obriva next to the clock so it can deliver your reminders; choose **Quit** in its tray menu to end it.

Obriva is packaged as a community add-on for [rustyfiles](https://github.com/gelenmedya/rustyfiles), the Rust file manager. When it runs inside rustyfiles it follows the host's look in real time: theme, colours, accent, font, text size, language, and window material. It also runs perfectly well on its own.

The desktop binary is `obriva` (`obriva.exe` on Windows), and the add-on id is `obriva`.

## Highlights

- 🗂️ **Spaces and projects.** Group projects into spaces, and keep each project's tasks separate. Projects can be archived and restored.
- ✅ **Checklists and Kanban.** Every project has a checklist and a Kanban board with drag-and-drop cards. Each keeps its own tasks, and Agenda and Calendar show both. Columns are configurable, including which one marks a task as done and an optional card limit that warns when exceeded.
- 🔎 **Command palette and quick capture.** `Ctrl+K` searches spaces, projects, tasks, and appointments, and runs commands. `Ctrl+N` creates a task from any view. Arrow keys, `Enter`, and `Space` move through tasks, open them, and complete them.
- 📦 **Archive, move, and duplicate.** Completed tasks keep their completion date and can be archived and restored. Tasks can be duplicated or moved to another project.
- 📅 **Agenda and Calendar.** `Ctrl+Shift+T` opens Today / Agenda. `Ctrl+Shift+C` opens the monthly Calendar. Tasks can have due dates, priorities, tags, notes, subtasks, and recurrence: daily, weekdays, weekly, monthly, or every N days, weeks, or months.
- 🕒 **Appointments.** Timed appointments (`citas`) live on Agenda and Calendar and can repeat, with an optional end date. Changing or deleting a repeating one asks whether it is for that date or the whole series.
- 🔔 **Reminders.** Windows notifications before each appointment and once a day for due tasks, while Obriva is open or in the tray.
- ↩️ **Undo, backups, and settings.** `Ctrl+Z` / `Ctrl+Y` undo workspace edits. Settings (`Ctrl+,`) cover language, theme, startup view, defaults, JSON backups, and import.
- 💾 **Local SQLite storage.** All data lives in `%APPDATA%\Obriva\obriva.db`, outside the install folder, so removing the app never touches your data.
- 🔁 **TaskFlow migration.** On first launch, an existing `%APPDATA%\TaskFlow\taskflow.db` is copied into the Obriva folder automatically. The original file is left untouched.
- 🔒 **Private by design.** Obriva makes no network requests and collects no telemetry.
- 🎨 **Live rustyfiles look.** Reads rustyfiles' `look.json` and applies theme, colours, accent, font, text size, language, and window material while the window is open.
- 🪟 **Native Windows materials.** Supports `mica`, `mica_alt`, `acrylic`, `solid`, and `glass` backdrops, with graceful fallback when a material is unavailable.
- 🌐 **English and Spanish UI.** Interface strings follow the rustyfiles language or the `--lang` flag.
- ⚡ **Fast, quiet startup.** Release builds are GUI apps with no console window, an embedded icon, and a DX12-first GPU backend on Windows.
- 🧭 **Flexible sidebar.** Collapse the sidebar or move it to any side from its context menu or with keyboard shortcuts.
- 🧱 **Modular workspace.** Domain, storage, UI state, desktop shell, and an MCP server entry point live in separate crates.

## Installation

### 1. Through rustyfiles

Obriva is proposed as a community add-on in [gelenmedya/rustyfiles#6509](https://github.com/gelenmedya/rustyfiles/pull/6509). Once that pull request is merged:

1. Open **rustyfiles**.
2. Go to **Settings → Add-ons**.
3. Find **Obriva**, choose **Install**, then **Open**.

Until then, you can install Obriva from a GitHub Release or build it from source, as described below.

### 2. Prebuilt Windows x64 release

1. Download `obriva-windows-x64.zip` from the [latest GitHub Release](https://github.com/ItsJhonAlex/Obriva/releases/latest).
2. Extract the zip. It contains a single `obriva.exe` at its root.
3. Run `obriva.exe`.

Every release is built by GitHub Actions on `windows-latest`, and the workflow prints the archive's SHA-256 and size in bytes. To verify your download:

```powershell
Get-FileHash -Algorithm SHA256 .\obriva-windows-x64.zip
```

### 3. Build from source

You need a stable Rust toolchain that supports **edition 2024** and `File::try_lock` (Rust 1.89 or newer). On Windows, use the MSVC toolchain.

```bash
git clone https://github.com/ItsJhonAlex/Obriva.git
cd Obriva
cargo build --release -p desktop-ui
```

The release binary is written to `target/release/obriva.exe` (or `target/release/obriva` on other platforms). The Cargo package is `desktop-ui`; the binary it produces is named `obriva`.

For quicker optimized builds while iterating, use the `fast` profile, which skips LTO and keeps incremental compilation:

```bash
cargo build --profile fast -p desktop-ui
```

## Usage

Start Obriva from rustyfiles, from the Start menu or Explorer, or from a terminal:

```text
obriva.exe
```

### Command-line options

rustyfiles launches Obriva with its current theme and language:

```text
obriva.exe --theme <system|light|dark|black> --lang <code>
```

| Option | Description |
| --- | --- |
| `--theme <system\|light\|dark\|black>` | Initial theme. Used as a fallback when `look.json` does not specify a theme. Also accepted as `--theme=<value>`. |
| `--lang <code>` | Initial interface language, for example `en` or `es`. Also accepted as `--lang=<value>`. The language in `look.json` takes precedence when present. |
| `--uninstall` | Asks the copy running from the same executable, even in the tray, to quit, waits for it up to 100 seconds, and exits with code 0. Unsaved changes are still asked about. Your data is kept, and there is nothing else to clean up: Obriva writes no Run keys or scheduled tasks. |

Unknown flags and leftover arguments are ignored, so future rustyfiles versions can pass extra arguments without breaking startup.

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+B` | Show or hide the sidebar |
| `Ctrl+Alt+←` / `Ctrl+Alt+→` | Move the sidebar to the left / right |
| `Ctrl+Alt+↑` / `Ctrl+Alt+↓` | Move the sidebar to the top / bottom |
| `Ctrl+K` | Search everything and run commands |
| `Ctrl+N` | Create a task from any view |
| `Ctrl+F` | Filter the current view |
| `←` `↑` `→` `↓` | Move through tasks, or through days in the Calendar |
| `Enter` | Open the highlighted task |
| `Space` | Complete or reopen the highlighted task |
| `Ctrl+Shift+T` | Open Today / Agenda |
| `Ctrl+Shift+C` | Open Calendar |
| `Ctrl+,` | Open Settings |
| `Ctrl+Z` | Undo the last workspace change |
| `Ctrl+Y` / `Ctrl+Shift+Z` | Redo |
| `Esc` | Close the open overlay, menu, or confirmation |

### rustyfiles look

On startup, Obriva reads `look.json` from the path in `RUSTYFILES_LOOK` when that variable is set, otherwise from `..\..\look.json` relative to the executable directory. It watches the file and applies changes live while the window is open:

- theme (`system`, `light`, `dark`, `black`)
- colours and accent
- font and text size
- language (`en`, `es`)
- window material (`mica`, `mica_alt`, `acrylic`, `solid`, `glass`)

If a backdrop is unavailable, Obriva falls back to Acrylic or Solid. `glass` uses the Acrylic backdrop when HyperGlass is not available, and the `black` theme always uses a solid background.

## Data & storage

Settings and the database stay outside the add-on install folder:

| Purpose | Path |
| --- | --- |
| Obriva database | `%APPDATA%\Obriva\obriva.db` |
| App settings | `%APPDATA%\Obriva\settings.json` |
| Backups | `%APPDATA%\Obriva\backups\` |
| Single-instance lock | `%APPDATA%\Obriva\obriva.lock` |
| Legacy TaskFlow database | `%APPDATA%\TaskFlow\taskflow.db` |

- If `obriva.db` does not exist and `taskflow.db` does, Obriva copies the legacy file into the Obriva folder and keeps the original in place. If the copy fails, it keeps reading the legacy file so no data is lost.
- If `APPDATA` is not set, Obriva falls back to `./Obriva/obriva.db`.
- Older databases are migrated automatically when opened, including `board` / `kanban_column`, Kanban column definitions, task details, subtasks, appointments, monthly recurrence day, repeating appointments, reminders, archived tasks, and column limits. The current schema version is **9**. The previous database is first copied to `backups\obriva-pre-migration-v<version>.db`; if that copy fails, nothing is migrated.
- A database written by a newer version of Obriva is not opened or changed. Update Obriva to use it.
- If the database cannot be loaded, Obriva starts empty, shows an error, and does **not** overwrite the original file.
- Appointments with an invalid title, date, or time are not shown, but they stay in the database. Settings shows how many there are.
- Only one Obriva runs at a time. Starting it again brings its window to the front, even from the tray.

Obriva saves one automatic backup per day (`obriva-auto-<date>.json`) and keeps the last 7. To make your own, use **Settings → Data & backups**, or copy `obriva.db` while Obriva is closed. Backups you create are never deleted automatically.

## Architecture

Obriva is a Cargo workspace. Each crate has one responsibility, and dependencies point inward toward the domain.

| Crate | Path | Responsibility |
| --- | --- | --- |
| `taskflow-core` | `crates/taskflow-core` | Pure domain model: spaces (`entorno`), projects (`proyecto`), tasks (`tarea`), appointments (`cita`), Agenda/Calendar queries, recurrence, search, reminders, and the `workspace`. No SQLite, no UI. |
| `taskflow-store` | `crates/taskflow-store` | SQLite persistence with `rusqlite` (bundled SQLite), schema migrations, UI preferences, and the TaskFlow → Obriva data migration. |
| `taskflow-ui` | `crates/taskflow-ui` | Framework-independent UI state and geometry: sidebar, menu placement, Kanban drag-and-drop, Agenda/Calendar state, undo history, and keyboard shortcuts. No `iced`. |
| `desktop-ui` | `crates/desktop-ui` | The `iced` 0.14 desktop shell that builds the `obriva` binary. Handles messages, views, persistence, settings, backups, CLI parsing, icons, and the live `look.json` integration. |
| `mcp-server` | `crates/mcp-server` | Entry point for a future MCP server. Today it only links `taskflow-core` and `taskflow-store`. |

```text
Obriva/
├── assets/                 # obriva.png, obriva.svg, obriva.ico
├── crates/
│   ├── taskflow-core/      # domain model
│   ├── taskflow-store/     # SQLite persistence
│   ├── taskflow-ui/        # framework-independent UI state
│   ├── desktop-ui/         # iced shell → obriva.exe
│   └── mcp-server/         # MCP entry point (scaffold)
├── .github/workflows/      # release workflow
├── AGENTS.md
├── CONTRIBUTING.md
├── SECURITY.md
└── LICENSE
```

## Releases and the rustyfiles add-on list

Pushing a `v*` tag such as `v0.1.2` starts the release workflow. It builds `obriva.exe` for `x86_64-pc-windows-msvc`, packages `obriva-windows-x64.zip`, prints the SHA-256 and size, and publishes a GitHub Release with the zip and `obriva.png`.

rustyfiles does not let add-ons update themselves; versions are pinned in its `addons.json`. Every new Obriva release therefore needs a pull request to [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) that updates `version`, `url`, `sha256`, and `size` in the Obriva entry. See [CONTRIBUTING.md](CONTRIBUTING.md) for the full process and the manifest template.

### Testing the add-on locally

1. Build a release zip with `obriva.exe` at the zip root.
2. Point a rustyfiles test copy at a local manifest:

   ```text
   RUSTYFILES_ADDONS_MANIFEST=<path to your addons.json>
   RUSTYFILES_CONFIG_DIR=<an empty folder>
   RUSTYFILES_MULTI_INSTANCE=1
   ```

3. Install, open, and remove the add-on from **Settings → Add-ons**.

## Roadmap

> The items below are **planned ideas**, not shipped features. Priorities may change.

- [ ] Budgets per space and project
- [ ] A financial ledger for projects and tasks (costs, income, and balances)
- [ ] Teams and personnel management
- [ ] Expanded MCP automation through `mcp-server`
- [ ] Real-time collaboration

## Contributing, Security & License

- **Contributing:** see [CONTRIBUTING.md](CONTRIBUTING.md) for setup, crate boundaries, code style, and the release process.
- **Security:** see [SECURITY.md](SECURITY.md) for supported versions and how to report a vulnerability privately.
- **License:** Obriva is released under the [MIT License](LICENSE).

<div align="center">

Made with Rust by [ItsJhonAlex](https://github.com/ItsJhonAlex)

</div>
