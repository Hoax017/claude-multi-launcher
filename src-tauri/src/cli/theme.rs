//! Color themes of the interactive menu, to compare readability.
//!
//! Proof of concept: `sobre` is the default. Another theme is picked with `CLAUDE_LAUNCHER_THEME=<name>` or the hidden option
//! `--theme <name>`, and `t` cycles through them in the menu.

use ratatui::style::{Color, Modifier, Style};

/// Accent of the app and of Claude Code (terracotta).
pub const ACCENT: Color = Color::Rgb(0xD9, 0x77, 0x57);

pub const THEME_ENV: &str = "CLAUDE_LAUNCHER_THEME";

/// Index in `THEMES` of the theme chosen by the user: `sobre`.
pub const DEFAULT_THEME: usize = 1;

/// Every style the menu draws with. `muted` replaces the dim text, which is
/// the hardest to read on most terminals.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub name: &'static str,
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
    // First look shipped, before `sobre` was chosen.
    Theme {
        name: "actuel",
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
        name: "sobre",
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
        name: "contraste",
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
        name: "claude",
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
        name: "mono",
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

/// Index of the theme named `name` (case-insensitive).
pub fn find(name: &str) -> Option<usize> {
    let name = name.trim();
    THEMES.iter().position(|t| t.name.eq_ignore_ascii_case(name))
}

pub fn names() -> String {
    THEMES.iter().map(|t| t.name).collect::<Vec<_>>().join(", ")
}

/// Removes `<flag> <value>` or `<flag>=<value>` from the arguments (hidden
/// options `--theme` and `--bars`). Only options before `--` count, the rest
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
    fn sobre_is_the_default() {
        assert_eq!(THEMES[DEFAULT_THEME].name, "sobre");
        assert_eq!(find("Sobre"), Some(1));
        assert_eq!(find(" mono "), Some(4));
        assert_eq!(find("rainbow"), None);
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
