/// Parsed launch arguments for Obriva.
///
/// Unknown flags and leftover values are ignored so a later rustyfiles build
/// can pass extra arguments without failing startup.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliArgs {
    pub theme: Option<String>,
    pub lang: Option<String>,
    pub uninstall: bool,
    /// Serve an assistant over stdin and stdout instead of opening the window.
    pub mcp: bool,
}

pub fn parse_args<I, S>(args: I) -> CliArgs
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut parsed = CliArgs::default();
    let mut iter = args.into_iter().peekable();

    while let Some(raw) = iter.next() {
        let arg = raw.as_ref();
        if arg == "--uninstall" {
            parsed.uninstall = true;
            continue;
        }
        if arg == "--mcp" {
            parsed.mcp = true;
            continue;
        }

        if let Some(value) = flag_value(arg, "--theme") {
            parsed.theme = Some(value.to_owned());
            continue;
        }
        if arg == "--theme" {
            if let Some(value) = take_value(&mut iter) {
                parsed.theme = Some(value);
            }
            continue;
        }

        if let Some(value) = flag_value(arg, "--lang") {
            parsed.lang = Some(value.to_owned());
            continue;
        }
        if arg == "--lang" {
            if let Some(value) = take_value(&mut iter) {
                parsed.lang = Some(value);
            }
            continue;
        }

        if arg.starts_with('-') {
            if !arg.contains('=')
                && iter
                    .peek()
                    .is_some_and(|next| !next.as_ref().starts_with('-'))
            {
                let _ = iter.next();
            }
            continue;
        }
    }

    parsed
}

fn flag_value<'a>(arg: &'a str, flag: &str) -> Option<&'a str> {
    arg.strip_prefix(flag)
        .and_then(|rest| rest.strip_prefix('='))
        .filter(|value| !value.is_empty())
}

fn take_value<I, S>(iter: &mut std::iter::Peekable<I>) -> Option<String>
where
    I: Iterator<Item = S>,
    S: AsRef<str>,
{
    let next = iter.peek()?;
    if next.as_ref().starts_with('-') {
        return None;
    }
    iter.next().map(|value| value.as_ref().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_theme_lang_and_uninstall() {
        let parsed = parse_args(["obriva", "--theme", "dark", "--lang", "es", "--uninstall"]);

        assert_eq!(parsed.theme.as_deref(), Some("dark"));
        assert_eq!(parsed.lang.as_deref(), Some("es"));
        assert!(parsed.uninstall);
    }

    #[test]
    fn parses_equals_form_flags() {
        let parsed = parse_args(["obriva.exe", "--theme=black", "--lang=en"]);

        assert_eq!(parsed.theme.as_deref(), Some("black"));
        assert_eq!(parsed.lang.as_deref(), Some("en"));
        assert!(!parsed.uninstall);
    }

    #[test]
    fn mcp_is_only_on_when_asked() {
        assert!(!parse_args(["obriva"]).mcp);
        let parsed = parse_args(["obriva", "--mcp", "--lang", "es"]);
        assert!(parsed.mcp);
        assert_eq!(parsed.lang.as_deref(), Some("es"));
    }

    #[test]
    fn ignores_unknown_flags_and_values() {
        let parsed = parse_args([
            "obriva",
            "--future-flag",
            "maybe",
            "--theme",
            "light",
            "--snip",
            "--lang=es",
            "leftover",
        ]);

        assert_eq!(parsed.theme.as_deref(), Some("light"));
        assert_eq!(parsed.lang.as_deref(), Some("es"));
        assert!(!parsed.uninstall);
    }

    #[test]
    fn missing_flag_values_are_ignored() {
        let parsed = parse_args(["obriva", "--theme", "--lang"]);

        assert_eq!(parsed.theme, None);
        assert_eq!(parsed.lang, None);
    }
}
