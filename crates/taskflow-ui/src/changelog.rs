//! Release notes and when to show them after an update.

use std::cmp::Reverse;
use std::fmt;

/// Last release that did not remember which version the user had seen.
pub const BEFORE_TRACKING: Version = Version::new(0, 1, 2);

/// `major.minor.patch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl Version {
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Accepts `1.2.3` and `v1.2.3`.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || {
            let part = parts.next()?;
            if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            part.parse().ok()
        };
        let version = Self::new(next()?, next()?, next()?);
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// Empty for notes written before any `###` heading.
    pub title: String,
    pub notes: Vec<Note>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The `**bold**` start of the note, if it has one.
    pub lead: Option<String>,
    pub text: String,
}

/// Reads `## 1.2.3` (or `## [1.2.3] - date`), `### Group` and `- note` lines.
/// Returns the releases that have notes, newest first.
pub fn parse(markdown: &str) -> Vec<Release> {
    let mut releases: Vec<Release> = Vec::new();
    let mut reading = false;
    let mut in_note = false;

    for line in markdown.lines().map(str::trim) {
        if let Some(heading) = line.strip_prefix("## ") {
            let first = heading.split_whitespace().next().unwrap_or_default();
            let version = Version::parse(first.trim_matches(['[', ']']));
            reading = version.is_some();
            in_note = false;
            if let Some(version) = version {
                releases.push(Release {
                    version,
                    groups: Vec::new(),
                });
            }
            continue;
        }
        let Some(release) = releases.last_mut().filter(|_| reading) else {
            continue;
        };
        if let Some(title) = line.strip_prefix("### ") {
            release.groups.push(Group {
                title: title.trim().to_owned(),
                notes: Vec::new(),
            });
            in_note = false;
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            if release.groups.is_empty() {
                release.groups.push(Group {
                    title: String::new(),
                    notes: Vec::new(),
                });
            }
            if let Some(group) = release.groups.last_mut() {
                group.notes.push(Note {
                    lead: None,
                    text: item.trim().to_owned(),
                });
            }
            in_note = true;
        } else if line.is_empty() || line.starts_with('#') {
            in_note = false;
        } else if in_note
            && let Some(note) = release.groups.last_mut().and_then(|g| g.notes.last_mut())
        {
            note.text.push(' ');
            note.text.push_str(line);
        }
    }

    for release in &mut releases {
        for group in &mut release.groups {
            for note in &mut group.notes {
                *note = Note::read(&note.text);
            }
        }
        release.groups.retain(|group| !group.notes.is_empty());
    }
    releases.retain(|release| !release.groups.is_empty());
    releases.sort_by_key(|release| Reverse(release.version));
    releases
}

impl Note {
    fn read(markdown: &str) -> Self {
        let plain = |text: &str| text.replace("**", "").replace('`', "").trim().to_owned();
        match markdown
            .strip_prefix("**")
            .and_then(|rest| rest.split_once("**"))
        {
            Some((lead, text)) => Self {
                lead: Some(plain(lead)),
                text: plain(text),
            },
            None => Self {
                lead: None,
                text: plain(markdown),
            },
        }
    }
}

/// Which releases the dialog lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    /// Only releases after this one. `None` lists them all.
    pub after: Option<Version>,
    pub up_to: Version,
}

impl Shown {
    pub fn releases(self, all: &[Release]) -> impl Iterator<Item = &Release> {
        all.iter().filter(move |release| {
            release.version <= self.up_to && self.after.is_none_or(|after| release.version > after)
        })
    }

    pub fn is_empty(self, all: &[Release]) -> bool {
        self.releases(all).next().is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Startup {
    /// This version, or a newer one, was already seen.
    Nothing,
    /// Nothing to tell, but remember the current version.
    Remember,
    /// Show these and remember the current version once they are closed.
    Show(Shown),
}

/// `used_before` tells an update from a release that remembered nothing apart
/// from a new installation.
pub fn on_startup(
    seen: Option<Version>,
    used_before: bool,
    current: Version,
    releases: &[Release],
) -> Startup {
    let previous = match seen {
        Some(seen) if seen >= current => return Startup::Nothing,
        Some(seen) => seen,
        None if used_before => BEFORE_TRACKING,
        None => return Startup::Remember,
    };
    let shown = Shown {
        after: Some(previous),
        up_to: current,
    };
    if shown.is_empty(releases) {
        Startup::Remember
    } else {
        Startup::Show(shown)
    }
}

impl Startup {
    /// For someone who asked not to be shown the notes. The version is still
    /// remembered, so turning them back on does not bring up old ones.
    pub fn silenced(self) -> Self {
        match self {
            Self::Show(_) => Self::Remember,
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "# Changelog\n\n- not a note\n\n\
        ## 0.2.0\n\n### New\n\n- **Agenda.** See `Ctrl+K` and\n  more.\n\n### Empty\n\n\
        ## [0.10.0] - 2027-01-01\r\n\r\n* Loose note\r\n\r\n\
        ## Unreleased\n\n- hidden\n\n\
        ## v0.3.0\n\n### Fixes\n- One\n- Two\n\n\
        ## 0.4.0\n";

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    fn versions(shown: Shown, all: &[Release]) -> Vec<String> {
        shown
            .releases(all)
            .map(|release| release.version.to_string())
            .collect()
    }

    #[test]
    fn versions_compare_by_number() {
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("0.99.99"));
        assert_eq!(v(" v1.2.3 ").to_string(), "1.2.3");
        for bad in ["", "1.2", "1.2.3.4", "1.2.x", "1..3", "+1.2.3", "1.2.3-rc1"] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn reads_releases_newest_first() {
        let all = parse(NOTES);
        let everything = Shown {
            after: None,
            up_to: v("9.0.0"),
        };
        assert_eq!(versions(everything, &all), ["0.10.0", "0.3.0", "0.2.0"]);

        assert_eq!(all[0].groups[0].title, "");
        assert_eq!(all[0].groups[0].notes[0].text, "Loose note");
        assert_eq!(all[1].groups[0].notes.len(), 2);
        assert_eq!(all[2].groups.len(), 1);
        assert_eq!(
            all[2].groups[0].notes[0],
            Note {
                lead: Some("Agenda.".to_owned()),
                text: "See Ctrl+K and more.".to_owned(),
            }
        );
    }

    #[test]
    fn an_update_shows_every_release_that_was_skipped() {
        let all = parse(NOTES);
        let Startup::Show(shown) = on_startup(Some(v("0.2.0")), true, v("0.10.0"), &all) else {
            panic!("expected notes");
        };
        assert_eq!(versions(shown, &all), ["0.10.0", "0.3.0"]);
    }

    #[test]
    fn notes_of_later_versions_stay_hidden() {
        let all = parse(NOTES);
        let Startup::Show(shown) = on_startup(Some(v("0.1.0")), true, v("0.2.0"), &all) else {
            panic!("expected notes");
        };
        assert_eq!(versions(shown, &all), ["0.2.0"]);
    }

    #[test]
    fn the_same_or_an_older_version_changes_nothing() {
        let all = parse(NOTES);
        assert_eq!(
            on_startup(Some(v("0.3.0")), true, v("0.3.0"), &all),
            Startup::Nothing
        );
        assert_eq!(
            on_startup(Some(v("0.3.0")), true, v("0.2.0"), &all),
            Startup::Nothing
        );
    }

    #[test]
    fn a_new_installation_only_remembers() {
        let all = parse(NOTES);
        assert_eq!(on_startup(None, false, v("0.2.0"), &all), Startup::Remember);
        assert!(matches!(
            on_startup(None, true, v("0.2.0"), &all),
            Startup::Show(_)
        ));
    }

    #[test]
    fn silenced_notes_only_remember() {
        let all = parse(NOTES);
        let update = on_startup(None, true, v("0.2.0"), &all);
        assert_eq!(update.silenced(), Startup::Remember);
        assert_eq!(Startup::Nothing.silenced(), Startup::Nothing);
    }

    #[test]
    fn an_update_without_notes_only_remembers() {
        let all = parse(NOTES);
        assert_eq!(
            on_startup(Some(v("0.3.0")), true, v("0.4.0"), &all),
            Startup::Remember
        );
    }
}
