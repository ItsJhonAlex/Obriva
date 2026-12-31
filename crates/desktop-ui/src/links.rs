//! Pages of the Obriva repository. They open in the user's browser, and only
//! when the user asks.

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectLink {
    Repository,
    /// Feedback, ideas and bug reports: the repository has no discussions.
    NewIssue,
    Contribute,
}

impl ProjectLink {
    pub fn url(self) -> &'static str {
        match self {
            Self::Repository => REPOSITORY,
            Self::NewIssue => concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new"),
            Self::Contribute => concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/main/CONTRIBUTING.md"),
        }
    }
}

/// The repository address without its scheme.
pub fn repository_label() -> &'static str {
    REPOSITORY.strip_prefix("https://").unwrap_or(REPOSITORY)
}

/// Opens `link` in the default browser. Returns false if that failed.
pub fn open(link: ProjectLink) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{HSTRING, PCWSTR, w};

        let url = HSTRING::from(link.url());
        // SAFETY: both strings end in zero and outlive the call.
        let result = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                &url,
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        // Values above 32 mean success.
        result.0 as usize > 32
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(link.url())
            .spawn()
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_link_stays_in_the_repository() {
        assert!(REPOSITORY.starts_with("https://github.com/"));
        assert!(repository_label().starts_with("github.com/"));
        for link in [ProjectLink::NewIssue, ProjectLink::Contribute] {
            assert!(link.url().starts_with(&format!("{REPOSITORY}/")));
        }
    }
}
