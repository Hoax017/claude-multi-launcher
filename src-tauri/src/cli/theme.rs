//! Color themes of the interactive menu. `t` switches to the next one and the
//! choice is kept in the launcher settings; `--theme <name>` applies one for a
//! single run. The ids are stored, the names shown come from `i18n`.

use ratatui::style::{Color, Modifier, Style};

use crate::i18n::{cli_strings, CliStrings};

/// Accent of the app and of Claude Code (terracotta).
pub const ACCENT: Color = Color::Rgb(0xD9, 0x77, 0x57);

/// Index in `THEMES` of the default theme: `plain`.
pub const DEFAULT_THEME: usize = 1;

/// Every style the menu draws with. `muted` replaces the dim text, which is
/// the hardest to read on most terminals.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// Stored in the settings; the name shown is `CliStrings::theme_names`.
    pub id: &'static str,
    /// Logo, "+ New profile", form border, focused field and cursor.
    pub accent: Style,
    /// Title and profile names.
    pub strong: Style,
    /// Version, folder label, key hints, closed status, usage, emails.
    pub muted: Style,
    /// "Desktop open", "CLI open".
    pub running: Style,
    pub error: Style,
    pub success: Style,
    /// Highlighted row of the list.
    pub selection: Style,
    /// Show badge dots in the profile's color.
    pub badge_colors: bool,
}

/// Resets the colors of every cell of the highlighted row, so it reads as one
/// plain bar whatever color its spans had.
const PLAIN_REVERSED: Style = Style::new()
    .fg(Color::Reset)
    .bg(Color::Reset)
    .add_modifier(Modifier::REVERSED.union(Modifier::BOLD));

pub const THEMES: [Theme; 5] = [
    // First look shipped: terracotta accent, dim secondary text.
    Theme {
        id: "classic",
        accent: Style::new().fg(ACCENT),
        strong: Style::new().add_modifier(Modifier::BOLD),
        muted: Style::new().add_modifier(Modifier::DIM),
        running: Style::new().fg(Color::Green),
        error: Style::new().fg(Color::Red),
        success: Style::new().fg(Color::Green),
        selection: Style::new().add_modifier(Modifier::REVERSED),
        badge_colors: true,
    },
    // Basic ANSI colors only: the terminal's own palette decides, light or
    // dark. No dim text.
    Theme {
        id: "plain",
        accent: Style::new().fg(Color::Cyan),
        strong: Style::new().add_modifier(Modifier::BOLD),
        muted: Style::new(),
        running: Style::new().fg(Color::Green),
        error: Style::new().fg(Color::Red),
        success: Style::new().fg(Color::Green),
        selection: PLAIN_REVERSED,
        badge_colors: true,
    },
    // Default text everywhere, bold for what matters, a dark blue bar with
    // white text for the selection (readable on light and dark backgrounds).
    Theme {
        id: "contrast",
        accent: Style::new().add_modifier(Modifier::BOLD.union(Modifier::UNDERLINED)),
        strong: Style::new().add_modifier(Modifier::BOLD),
        muted: Style::new(),
        running: Style::new().fg(Color::Green).add_modifier(Modifier::BOLD),
        error: Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
        success: Style::new().fg(Color::Green).add_modifier(Modifier::BOLD),
        selection: Style::new()
            .fg(Color::Rgb(0xFF, 0xFF, 0xFF))
            .bg(Color::Rgb(0x00, 0x4A, 0xAD))
            .add_modifier(Modifier::BOLD),
        badge_colors: true,
    },
    // Claude's terracotta as the only color, default text, black on
    // terracotta for the selection.
    Theme {
        id: "claude",
        accent: Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
        strong: Style::new().add_modifier(Modifier::BOLD),
        muted: Style::new(),
        running: Style::new().fg(ACCENT),
        error: Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
        success: Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
        selection: Style::new()
            .fg(Color::Rgb(0x00, 0x00, 0x00))
            .bg(ACCENT)
            .add_modifier(Modifier::BOLD),
        badge_colors: true,
    },
    // No color at all: bold, underline and reverse video only.
    Theme {
        id: "mono",
        accent: Style::new().add_modifier(Modifier::BOLD),
        strong: Style::new().add_modifier(Modifier::BOLD),
        muted: Style::new(),
        running: Style::new().add_modifier(Modifier::BOLD.union(Modifier::UNDERLINED)),
        error: Style::new().add_modifier(Modifier::BOLD.union(Modifier::UNDERLINED)),
        success: Style::new().add_modifier(Modifier::BOLD),
        selection: PLAIN_REVERSED,
        badge_colors: false,
    },
];

/// Index of the theme given by id or by its English or French name.
pub fn find(name: &str) -> Option<usize> {
    let ids: Vec<&str> = THEMES.iter().map(|t| t.id).collect();
    lookup(name, &ids, |s| &s.theme_names)
}

/// Index of the theme stored in the settings, the default when it is unset
/// or unknown (an older or newer version may have written it).
pub fn from_settings(id: Option<&str>) -> usize {
    id.and_then(find).unwrap_or(DEFAULT_THEME)
}

/// "plain (Sobre), ..." for error messages.
pub fn names(s: &CliStrings) -> String {
    let ids: Vec<&str> = THEMES.iter().map(|t| t.id).collect();
    describe(&ids, &s.theme_names)
}

/// Lowercase, without accents, words joined by `-`: "Contraste élevé" and
/// "contraste-eleve" match.
pub(crate) fn fold(text: &str) -> String {
    let lower = text.trim().to_lowercase();
    let plain: String = lower
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            '_' => ' ',
            c => c,
        })
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join("-")
}

/// Position of `name` among `ids` or their English and French names.
pub(crate) fn lookup(
    name: &str,
    ids: &[&str],
    labels: fn(&CliStrings) -> &[&'static str; 5],
) -> Option<usize> {
    let wanted = fold(name);
    if wanted.is_empty() {
        return None;
    }
    let en = labels(cli_strings("en"));
    let fr = labels(cli_strings("fr"));
    (0..ids.len()).find(|&i| [ids[i], en[i], fr[i]].iter().any(|n| fold(n) == wanted))
}

pub(crate) fn describe(ids: &[&str], labels: &[&str; 5]) -> String {
    ids.iter()
        .zip(labels)
        .map(|(id, label)| format!("{id} ({label})"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Removes `<flag> <value>` or `<flag>=<value>` from the arguments (options
/// `--theme` and `--bars`, accepted with any command). Only options before `--` count, the rest
/// belongs to claude.
pub fn take_option(args: Vec<String>, flag: &str) -> (Vec<String>, Option<String>) {
    let with_value = format!("{flag}=");
    let mut rest = Vec::with_capacity(args.len());
    let mut theme = None;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        if arg == "--" {
            rest.push(arg);
            rest.extend(iter);
            break;
        }
        if arg == flag {
            theme = Some(iter.next().unwrap_or_default());
        } else if let Some(value) = arg.strip_prefix(&with_value) {
            theme = Some(value.to_string());
        } else {
            rest.push(arg);
        }
    }
    (rest, theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn plain_is_the_default_and_names_match_in_both_languages() {
        assert_eq!(THEMES[DEFAULT_THEME].id, "plain");
        assert_eq!(find("Sobre"), Some(1));
        assert_eq!(find("plain"), Some(1));
        assert_eq!(find("Contraste élevé"), Some(2));
        assert_eq!(find("high-contrast"), Some(2));
        assert_eq!(find(" MONO "), Some(4));
        assert_eq!(find("rainbow"), None);
        assert_eq!(find(""), None);
        assert_eq!(from_settings(None), DEFAULT_THEME);
        assert_eq!(from_settings(Some("rainbow")), DEFAULT_THEME);
        assert_eq!(from_settings(Some("claude")), 3);
        assert!(names(cli_strings("fr")).starts_with("classic (Classique), plain (Sobre)"));
    }

    #[test]
    fn theme_option_is_taken_out_of_the_arguments() {
        assert_eq!(
            take_option(strings(&["--theme", "mono"]), "--theme"),
            (vec![], Some("mono".into()))
        );
        assert_eq!(
            take_option(strings(&["list", "--theme=claude"]), "--theme"),
            (strings(&["list"]), Some("claude".into()))
        );
        assert_eq!(
            take_option(strings(&["start", "perso", "--", "--theme", "x"]), "--theme"),
            (strings(&["start", "perso", "--", "--theme", "x"]), None)
        );
    }
}
