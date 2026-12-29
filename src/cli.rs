//! Startup argument parsing.
//!
//! rustypad accepts one optional file path. It also understands the arguments
//! RustyFiles passes to add-ons (`--theme <name>` and `--lang <code>`) and
//! ignores unknown flags quietly, as the RustyFiles add-on contract requires.
//!
//! # Handling ambiguous arguments
//!
//! RustyFiles may pass more flags in later versions. An unknown long flag
//! written as `--name value` tentatively consumes the following non-flag word
//! so its value cannot be mistaken for a document path. An unknown short flag
//! or a flag written as `--name=value` consumes nothing. Use `--open <path>`
//! or a literal `--` before the path when the meaning is ambiguous.

use std::ffi::OsString;
use std::path::PathBuf;

/// Theme requested on the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestedTheme {
    /// Follow the operating system.
    System,
    /// Use the light palette.
    Light,
    /// Use the dark palette.
    Dark,
    /// Use the opaque Black theme.
    Black,
}

impl RequestedTheme {
    /// Parses a `--theme` value (case-insensitive).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "black" => Some(Self::Black),
            _ => None,
        }
    }
}

/// Options collected from the process arguments.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartupOptions {
    /// The document path to open, if any.
    pub path: Option<PathBuf>,
    /// A theme requested on the command line. `None` means "no request".
    pub theme: Option<RequestedTheme>,
    /// The language code passed by RustyFiles or the user (`en`, `ru`, `ko`,
    /// `system`, ...).
    pub lang: Option<String>,
}

fn is_flag(arg: &OsString) -> bool {
    let text = arg.to_string_lossy();
    text.starts_with('-') && text != "-"
}

/// Parses arguments that do not include the executable name.
///
/// - `--theme <system|light|dark|black>` (or `--theme=...`) sets the requested
///   theme. Unknown values are ignored.
/// - `--lang <code>` (or `--lang=...`) records the language code.
/// - `--open <path>` (or `--open=...`) names the document explicitly.
/// - Unknown flags are ignored quietly; a long `--flag value` consumes the
///   following non-flag word as the flag's value.
/// - The first positional argument is opened as a file. A literal `--` ends
///   flag parsing, so files whose names start with `-` can still be opened.
/// - Extra positional arguments are ignored; tabs arrive in a later release.
pub fn parse_startup_args<I>(args: I) -> StartupOptions
where
    I: IntoIterator<Item = OsString>,
{
    let mut options = StartupOptions::default();
    let mut args = args.into_iter().peekable();
    let mut flags_ended = false;

    while let Some(arg) = args.next() {
        if flags_ended {
            set_path_if_empty(&mut options, arg);
            continue;
        }

        if arg == "--" {
            flags_ended = true;
            continue;
        }

        // Split `--flag=value` without allocating for the common flag case.
        let text = arg.to_string_lossy().into_owned();
        let (name, inline_value) = match text.split_once('=') {
            Some((name, value)) => (name, Some(value.to_string())),
            None => (text.as_str(), None),
        };

        match name {
            "--theme" => {
                if let Some(value) = option_value(inline_value, &mut args)
                    && let Some(theme) = RequestedTheme::parse(&value)
                {
                    options.theme = Some(theme);
                }
                continue;
            }
            "--lang" => {
                if let Some(value) = option_value(inline_value, &mut args) {
                    let code = value.trim();
                    if !code.is_empty() && !code.chars().any(char::is_control) {
                        options.lang = Some(code.to_string());
                    }
                }
                continue;
            }
            "--open" => {
                if let Some(value) = option_value(inline_value, &mut args) {
                    let value = value.trim();
                    if !value.is_empty() && options.path.is_none() {
                        options.path = Some(PathBuf::from(value));
                    }
                }
                continue;
            }
            _ => {}
        }

        if is_flag(&arg) {
            // Unknown flags are ignored quietly. A long flag written without
            // `=` tentatively consumes the following non-flag word so a future
            // RustyFiles flag such as `--font-scale 120` cannot be mistaken for
            // a document path.
            let long_without_value =
                text.starts_with("--") && !text.contains('=') && text.len() > 2;
            if long_without_value
                && let Some(next) = args.peek()
                && !is_flag(next)
            {
                args.next();
            }
            continue;
        }

        set_path_if_empty(&mut options, arg);
    }

    options
}

/// Returns the value of a known option from `--name=value` or the next
/// argument. A flag-like next argument is not consumed as a value.
fn option_value<I>(inline: Option<String>, args: &mut std::iter::Peekable<I>) -> Option<String>
where
    I: Iterator<Item = OsString>,
{
    if let Some(value) = inline {
        return Some(value);
    }
    match args.peek() {
        Some(next) if !is_flag(next) => args
            .next()
            .map(|value| value.to_string_lossy().into_owned()),
        _ => None,
    }
}

fn set_path_if_empty(options: &mut StartupOptions, arg: OsString) {
    if options.path.is_none() && !arg.is_empty() {
        options.path = Some(PathBuf::from(arg));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> StartupOptions {
        parse_startup_args(args.iter().map(OsString::from))
    }

    #[test]
    fn no_arguments_gives_an_untitled_start() {
        assert_eq!(parse(&[]), StartupOptions::default());
    }

    #[test]
    fn a_plain_path_is_taken_as_the_document() {
        let options = parse(&["notes.txt"]);
        assert_eq!(options.path, Some(PathBuf::from("notes.txt")));
        assert_eq!(options.theme, None);
        assert_eq!(options.lang, None);
    }

    #[test]
    fn rustyfiles_theme_and_language_flags_are_understood() {
        let options = parse(&["--theme", "dark", "--lang", "ru-RU"]);
        assert_eq!(options.path, None);
        assert_eq!(options.theme, Some(RequestedTheme::Dark));
        assert_eq!(options.lang.as_deref(), Some("ru-RU"));

        let options = parse(&[
            "--theme",
            "black",
            "--lang",
            "en",
            "C:\\My Notes\\Привет.txt",
        ]);
        assert_eq!(options.theme, Some(RequestedTheme::Black));
        assert_eq!(options.lang.as_deref(), Some("en"));
        assert_eq!(
            options.path,
            Some(PathBuf::from("C:\\My Notes\\Привет.txt"))
        );
    }

    #[test]
    fn every_theme_name_is_recognised_case_insensitively() {
        for (text, expected) in [
            ("system", RequestedTheme::System),
            ("Light", RequestedTheme::Light),
            ("DARK", RequestedTheme::Dark),
            ("Black", RequestedTheme::Black),
        ] {
            assert_eq!(parse(&["--theme", text]).theme, Some(expected));
        }
        assert_eq!(parse(&["--theme=dark"]).theme, Some(RequestedTheme::Dark));
        assert_eq!(parse(&["--lang=system"]).lang.as_deref(), Some("system"));
    }

    #[test]
    fn unknown_flags_are_ignored_and_do_not_become_paths() {
        let options = parse(&[
            "--future-flag",
            "value",
            "--other=1",
            "--theme",
            "neon",
            "--lang",
            "ru",
            "real.txt",
        ]);
        assert_eq!(options.path, Some(PathBuf::from("real.txt")));
        assert_eq!(
            options.theme, None,
            "an unknown theme value must not override settings"
        );
        assert_eq!(options.lang.as_deref(), Some("ru"));
    }

    #[test]
    fn a_missing_value_never_eats_the_next_flag() {
        let options = parse(&["--theme", "--lang", "ru", "--open", "--", "notes.txt"]);
        assert_eq!(options.theme, None);
        assert_eq!(options.lang.as_deref(), Some("ru"));
        assert_eq!(options.path, Some(PathBuf::from("notes.txt")));

        let options = parse(&["--lang", "-x", "real.txt"]);
        assert_eq!(options.lang, None);
        assert_eq!(options.path, Some(PathBuf::from("real.txt")));

        let options = parse(&["--theme", "dark", "--theme", "neon"]);
        assert_eq!(
            options.theme,
            Some(RequestedTheme::Dark),
            "an invalid later value keeps the earlier valid one"
        );
    }

    #[test]
    fn a_double_dash_allows_a_file_name_that_starts_with_a_dash() {
        let options = parse(&["--theme", "dark", "--", "--notes.txt"]);
        assert_eq!(options.path, Some(PathBuf::from("--notes.txt")));
        assert_eq!(options.theme, Some(RequestedTheme::Dark));

        let options = parse(&["--", "-odd-name.txt", "second.txt"]);
        assert_eq!(options.path, Some(PathBuf::from("-odd-name.txt")));
    }

    #[test]
    fn open_spelling_handles_spaces_unicode_and_relative_paths() {
        let options = parse(&["--theme", "light", "--open", r"B:\Мои файлы\заметки.txt"]);
        assert_eq!(
            options.path,
            Some(PathBuf::from(r"B:\Мои файлы\заметки.txt"))
        );
        assert_eq!(options.theme, Some(RequestedTheme::Light));

        let options = parse(&["--open=relative notes.txt"]);
        assert_eq!(options.path, Some(PathBuf::from("relative notes.txt")));

        // A positional path already chosen is not replaced by --open.
        let options = parse(&["first.txt", "--open", "second.txt"]);
        assert_eq!(options.path, Some(PathBuf::from("first.txt")));
    }

    #[test]
    fn only_the_first_positional_argument_is_opened() {
        let options = parse(&["first.txt", "second.txt"]);
        assert_eq!(options.path, Some(PathBuf::from("first.txt")));
    }

    #[test]
    fn flags_missing_a_value_are_ignored() {
        assert_eq!(parse(&["--theme"]), StartupOptions::default());
        assert_eq!(parse(&["--lang"]), StartupOptions::default());
        assert_eq!(parse(&["--open"]), StartupOptions::default());
        assert_eq!(parse(&["--theme="]), StartupOptions::default());
        assert_eq!(parse(&[""]), StartupOptions::default());
    }

    #[test]
    fn a_single_dash_is_treated_as_a_file_name_not_a_flag() {
        let options = parse(&["-"]);
        assert_eq!(options.path, Some(PathBuf::from("-")));
    }
}
