//! Usage bars of the interactive menu (5-hour and 7-day windows).
//!
//! Proof of concept: several styles to compare, picked with
//! `CLAUDE_LAUNCHER_BARS=<name>` or the hidden option `--bars <name>`, and
//! cycled live with `b` in the menu.

use ratatui::style::Color;

pub const BARS_ENV: &str = "CLAUDE_LAUNCHER_BARS";

/// Widest bar, in terminal cells, frame included.
pub const MAX_WIDTH: usize = 10;
/// Narrower than this, the bar is left out and only the percentage stays.
pub const MIN_WIDTH: usize = 4;

pub const STYLES: [&str; 5] = ["blocs", "fins", "huitiemes", "points", "crochets"];

/// Characters of a bar, split so the filled part can be colored alone.
#[derive(Debug, PartialEq, Eq)]
pub struct Bar {
    pub open: &'static str,
    pub filled: String,
    pub empty: String,
    pub close: &'static str,
}

/// Index of the style named `name` (case-insensitive, accents ignored for
/// "huitièmes").
pub fn find(name: &str) -> Option<usize> {
    let name = name.trim().to_lowercase().replace('è', "e");
    STYLES.iter().position(|s| *s == name)
}

pub fn names() -> String {
    STYLES.join(", ")
}

/// Green, then yellow from 50 %, red from 80 %. Basic ANSI colors, so the
/// terminal's palette keeps them readable on light and dark backgrounds.
pub fn level_color(percent: u8) -> Color {
    match percent {
        0..=49 => Color::Green,
        50..=79 => Color::Yellow,
        _ => Color::Red,
    }
}

/// Filled cells out of `cells`: never empty above 0 % and never full below
/// 100 %, so a small usage stays visible and a full bar means the limit.
fn filled_cells(percent: u8, cells: usize) -> usize {
    let percent = percent.min(100) as usize;
    let n = (percent * cells + 50) / 100;
    match percent {
        0 => 0,
        100 => cells,
        _ => n.clamp(1, cells.saturating_sub(1).max(1)),
    }
}

/// Bar of `width` cells (frame included) for `percent`.
pub fn render(style: usize, percent: u8, width: usize) -> Bar {
    let simple = |fill: &str, empty: &str, open: &'static str, close: &'static str| {
        let inner = width - open.chars().count() - close.chars().count();
        let f = filled_cells(percent, inner);
        Bar {
            open,
            filled: fill.repeat(f),
            empty: empty.repeat(inner - f),
            close,
        }
    };
    match STYLES[style % STYLES.len()] {
        "fins" => simple("━", "─", "", ""),
        "points" => simple("●", "○", "", ""),
        "crochets" => simple("#", "-", "[", "]"),
        "huitiemes" => {
            // Eighths of a cell: 8 times finer than the other styles.
            const PARTS: [&str; 8] = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
            let inner = width - 2;
            let percent = percent.min(100) as usize;
            let mut eighths = (percent * inner * 8 + 50) / 100;
            if percent > 0 {
                eighths = eighths.max(1);
            }
            let (full, part) = (eighths / 8, eighths % 8);
            let used = full + usize::from(part > 0);
            Bar {
                open: "▕",
                filled: "█".repeat(full) + PARTS[part],
                empty: " ".repeat(inner - used),
                close: "▏",
            }
        }
        _ => simple("█", "░", "", ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(bar: &Bar) -> String {
        format!("{}{}{}{}", bar.open, bar.filled, bar.empty, bar.close)
    }

    #[test]
    fn every_style_keeps_its_width() {
        for style in 0..STYLES.len() {
            for width in MIN_WIDTH..=MAX_WIDTH {
                for percent in [0, 1, 19, 50, 99, 100, 150] {
                    let bar = render(style, percent, width);
                    assert_eq!(text(&bar).chars().count(), width, "{} {percent}%", STYLES[style]);
                }
            }
        }
    }

    #[test]
    fn small_and_full_usage_stay_distinct() {
        assert_eq!(text(&render(0, 0, 8)), "░░░░░░░░");
        assert_eq!(text(&render(0, 1, 8)), "█░░░░░░░");
        assert_eq!(text(&render(0, 50, 8)), "████░░░░");
        assert_eq!(text(&render(0, 99, 8)), "███████░");
        assert_eq!(text(&render(0, 100, 8)), "████████");
        assert_eq!(text(&render(4, 35, 10)), "[###-----]");
        assert_eq!(text(&render(2, 19, 10)), "▕█▌      ▏");
    }

    #[test]
    fn levels_and_names() {
        assert_eq!(level_color(49), Color::Green);
        assert_eq!(level_color(50), Color::Yellow);
        assert_eq!(level_color(80), Color::Red);
        assert_eq!(find("Huitièmes"), Some(2));
        assert_eq!(find("blocs"), Some(0));
        assert_eq!(find("x"), None);
    }
}
