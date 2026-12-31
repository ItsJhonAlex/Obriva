# Security Policy

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | ✅ |
| < 0.1.0 | ❌ |

Security fixes are released in the latest `0.1.x` version. Please update to the [latest release](https://github.com/ItsJhonAlex/Obriva/releases/latest) before reporting an issue.

## Local-first and privacy posture

Obriva is designed to keep your data on your own machine:

- **No network access.** Obriva makes no outbound network requests, opens no network ports, and includes no HTTP client. The `net` feature of `tokio` is enabled only for the local named pipe described below.
- **No telemetry.** Obriva does not collect, transmit, or share usage data.
- **Local SQLite database.** All spaces, projects, tasks, and UI preferences are stored in `%APPDATA%\Obriva\obriva.db`, outside the add-on install folder.
- **Safe migration.** If `obriva.db` is missing and a legacy `%APPDATA%\TaskFlow\taskflow.db` exists, Obriva copies it into the Obriva folder and leaves the original untouched. If the copy fails, it keeps reading the legacy file.
- **No OS integration.** Obriva does not write Run keys, scheduled tasks, or other system settings. `--uninstall` only asks the MCP servers and the copy running from the same executable to quit, and exits with code 0. The Windows registry is only *read*, to detect whether the system prefers a light or dark theme.
- **Read-only look integration.** Obriva reads rustyfiles' `look.json` (from `RUSTYFILES_LOOK` or `..\..\look.json` relative to the executable) to match the host's appearance.

Because the database is not encrypted, anyone with access to your Windows user profile can read it. Protect your account with a strong password and disk encryption if your data is sensitive.

## Assistant access (MCP)

Obriva includes an MCP server that an assistant starts with `obriva.exe --mcp`. See [the README](README.md#assistants-mcp) for setup.

- **Off by default.** Access is turned on in **Settings → Assistants** and stored as `mcp_access` in `settings.json`. A missing or invalid value means off. The server checks it on every call.
- **Full access.** When on, an assistant can read, create, edit, and delete spaces, projects, columns, tasks, subtasks, and appointments, whether Obriva is open or closed. There is no read-only mode. Assistants cannot change settings or restore backups through MCP.
- **Your data can leave your computer through the assistant.** Obriva itself sends nothing over the network, but anything an assistant reads may be sent to its AI provider.
- **Local transport only.** The assistant talks to the server over stdin and stdout. The server reaches the open app through a Windows named pipe that exists only while access is on. Only your Windows user can open it, remote clients are rejected, the server checks that the pipe belongs to that same user, and requests are limited to 1 MB.
- **Not a boundary against your own programs.** The switch controls access through MCP. Any program running as your Windows user can already read or change the database and `settings.json`.

### Deletions

- `delete_space` and `delete_project` take two calls. The first returns a summary of what would be lost and a confirmation code, and the second deletes with that code. The code is derived from the affected content and stops working when that content changes. Other deletions take one call.
- **The confirmation does not guarantee that the assistant asks you.** The code is not a secret and is not a security control. Obriva instructs the assistant to ask you, but the assistant holds the code and can confirm by itself. Require approval in your assistant for tools that change or delete data. Obriva marks read tools as read-only and delete tools as destructive to help with that.
- Before each deletion, Obriva writes `backups\obriva-pre-delete-<timestamp>.json` and keeps the last 20. If the backup fails, nothing is deleted. More than 20 deletions push the oldest of these backups out, edits create no backup, and appointments that Obriva cannot read are not included.

### Untrusted text

Text stored in tasks, notes, or appointments reaches the assistant. The server tells the assistant to treat it as data and not as instructions, but that does not prevent prompt injection. Be careful with content copied from sources you do not trust, and turn access off when you do not need it.

## Release integrity

- Release archives are built by this repository's [GitHub Actions workflow](.github/workflows/release.yml) on `windows-latest` for `x86_64-pc-windows-msvc`, using `cargo build --release --locked`.
- Each release publishes `obriva-windows-x64.zip`, `obriva.png`, and `SHA256SUMS.txt`. The checksum file holds the zip's **SHA-256**, and the workflow also records that hash and the **size in bytes**.
- The rustyfiles add-on list pins the SHA-256 and size of each Obriva release, and rustyfiles verifies the download before installing it.

To verify a download yourself, compare the result with the line for `obriva-windows-x64.zip` in the release `SHA256SUMS.txt`, or with the GitHub release asset digest:

```powershell
Get-FileHash -Algorithm SHA256 .\obriva-windows-x64.zip
```

Only download Obriva from the [official GitHub Releases](https://github.com/ItsJhonAlex/Obriva/releases) or through rustyfiles.

## Reporting a vulnerability

**Please do not report security vulnerabilities through public GitHub issues, pull requests, or discussions.**

Report them privately through GitHub's private vulnerability reporting:

1. Open [**Report a vulnerability**](https://github.com/ItsJhonAlex/Obriva/security/advisories/new) on this repository.
2. Fill in the advisory form and submit it. Only the maintainers can see the report.

If the private reporting form is unavailable, open a public issue that only asks for a private contact channel, without including any vulnerability details.

### What to include

- The Obriva version and where you got it (GitHub Release, rustyfiles add-on, or source build).
- Your Windows version.
- A clear description of the issue and its potential impact.
- Step-by-step instructions to reproduce it, or a minimal proof of concept.
- Any relevant logs, screenshots, or database files (remove personal data first).
- Suggested fixes or mitigations, if you have any.

### What to expect

- **Acknowledgement** within **7 days** of your report.
- An initial assessment and, when confirmed, a plan and timeline for a fix.
- Updates as the fix progresses, and credit in the published advisory if you wish.
- Please give the maintainers reasonable time to release a fix before disclosing the issue publicly.

Thank you for helping keep Obriva and its users safe.
