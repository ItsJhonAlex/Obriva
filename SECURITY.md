# Security Policy

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | ✅ |
| < 0.1.0 | ❌ |

Security fixes are released in the latest `0.1.x` version. Please update to the [latest release](https://github.com/ItsJhonAlex/Obriva/releases/latest) before reporting an issue.

## Local-first and privacy posture

Obriva is designed to keep your data on your own machine:

- **No network access.** Obriva makes no outbound network requests and includes no HTTP client or networking library.
- **No telemetry.** Obriva does not collect, transmit, or share usage data.
- **Local SQLite database.** All spaces, projects, tasks, and UI preferences are stored in `%APPDATA%\Obriva\obriva.db`, outside the add-on install folder.
- **Safe migration.** If `obriva.db` is missing and a legacy `%APPDATA%\TaskFlow\taskflow.db` exists, Obriva copies it into the Obriva folder and leaves the original untouched. If the copy fails, it keeps reading the legacy file.
- **No OS integration.** Obriva does not write Run keys, scheduled tasks, or other system settings. `--uninstall` only asks the running copy to quit and exits with code 0. The Windows registry is only *read*, to detect whether the system prefers a light or dark theme.
- **Read-only look integration.** Obriva reads rustyfiles' `look.json` (from `RUSTYFILES_LOOK` or `..\..\look.json` relative to the executable) to match the host's appearance.

Because the database is not encrypted, anyone with access to your Windows user profile can read it. Protect your account with a strong password and disk encryption if your data is sensitive.

## Release integrity

- Release archives are built by this repository's [GitHub Actions workflow](.github/workflows/release.yml) on `windows-latest` for `x86_64-pc-windows-msvc`, using `cargo build --release --locked`.
- Each release publishes `obriva-windows-x64.zip` and `obriva.png`, and the workflow records the zip's **SHA-256** and **size in bytes**.
- The rustyfiles add-on list pins the SHA-256 and size of each Obriva release, and rustyfiles verifies the download before installing it.

To verify a download yourself, compare the result with the value reported by the release workflow or by the GitHub release asset digest:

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
