# Obriva

Obriva is a local task workspace for Windows. It keeps spaces, projects, checklists, and Kanban boards in a SQLite database, and it is packaged as a community add-on for [rustyfiles](https://github.com/gelenmedya/rustyfiles).

The desktop binary is `obriva` (`obriva.exe` on Windows). The add-on id is `obriva`.

## Features

- Spaces, projects, checklists, and Kanban boards with drag and drop
- Local SQLite storage under `%APPDATA%\Obriva\obriva.db`
- Seamless reuse of existing TaskFlow data at `%APPDATA%\TaskFlow\taskflow.db`
- Live rustyfiles look: theme, colours, accent, font, text size, language, and window material
- English and Spanish interface strings

## Build

```bash
cargo test --workspace
cargo check --workspace
cargo clippy --workspace
cargo run -p desktop-ui
cargo build --release -p desktop-ui
```

The release binary is `target/release/obriva` (`obriva.exe` on Windows).

## Command line

rustyfiles starts Obriva with:

```text
obriva.exe --theme <system|light|dark|black> --lang <code>
```

`--uninstall` exits immediately with code 0. Obriva does not write Run keys, scheduled tasks, or other OS integration, so uninstall is a no-op.

Unknown flags and leftover arguments are ignored.

## Data

Settings and the database stay outside the add-on install folder:

- New data: `%APPDATA%\Obriva\obriva.db`
- Legacy data: `%APPDATA%\TaskFlow\taskflow.db`

If `obriva.db` is missing and `taskflow.db` exists, Obriva copies the legacy file into the Obriva folder and keeps the original in place.

## rustyfiles look

On startup Obriva reads `look.json` from `RUSTYFILES_LOOK` when that variable is set, otherwise from `..\..\look.json` relative to the executable directory. It watches the file and applies theme, colours, accent, font, text size, language, and material while the window is open.

Supported materials on Windows: `mica`, `mica_alt`, `acrylic`, `solid`, and `glass`. If a backdrop is unavailable, Obriva falls back to Acrylic or Solid. `glass` uses the Acrylic backdrop when HyperGlass is not available.

## Local add-on testing

1. Build a release zip with `obriva.exe` at the zip root.
2. Point a rustyfiles test copy at a local manifest:

```text
RUSTYFILES_ADDONS_MANIFEST=<path to your addons.json>
RUSTYFILES_CONFIG_DIR=<an empty folder>
RUSTYFILES_MULTI_INSTANCE=1
```

3. Install, open, and remove the add-on from Settings › Add-ons.

## Release

Push a `v*` tag such as `v0.1.0`. The GitHub Actions workflow builds `obriva.exe` on `windows-latest` (`x86_64-pc-windows-msvc`), packages `obriva-windows-x64.zip`, prints the SHA-256 and size in bytes, and publishes the GitHub Release with `GITHUB_TOKEN`.

After the release exists, copy the SHA-256 and size into the list entry and open a pull request against [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) that adds the entry to `addons.json`. Suggested title: `Obriva joins the add-on list`.

## `addons.json` entry template

Replace `sha256` and `size` with the values printed by the release workflow.

```json
{
  "id": "obriva",
  "name": "Obriva",
  "version": "0.1.0",
  "license": "MIT",
  "by": "community",
  "author": "ItsJhonAlex",
  "experimental": true,
  "source": "https://github.com/ItsJhonAlex/taskflow-rs",
  "files": {
    "x64": {
      "url": "https://github.com/ItsJhonAlex/taskflow-rs/releases/download/v0.1.0/obriva-windows-x64.zip",
      "sha256": "<64 hex digits>",
      "size": 1234567
    }
  },
  "uninstall": "--uninstall",
  "icon": "https://github.com/ItsJhonAlex/taskflow-rs/releases/download/v0.1.0/obriva.png",
  "summary": "A local task workspace with spaces, projects, checklists, and Kanban boards.",
  "description": "Obriva keeps spaces, projects, checklists, and Kanban boards in a local SQLite database. It follows the rustyfiles look while it runs: theme, colours, accent, font, text size, language, and window material. Existing TaskFlow data under %APPDATA%\\TaskFlow is copied into %APPDATA%\\Obriva on first launch. It sends nothing over the network.",
  "usage": "Install it, then Open it. Create a space, add a project, and switch between Checklist and Kanban. Right-click the sidebar to collapse it or move it to another side. Data stays in %APPDATA%\\Obriva."
}
```

## License

MIT. See [LICENSE](LICENSE).
