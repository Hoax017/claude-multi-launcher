//! Usage bars of the interactive menu (5-hour and 7-day windows): thin lines,
//! `━━━━──────`, colored by level.

use ratatui::style::Color;

/// Widest bar, in terminal cells.
pub const MAX_WIDTH: usize = 10;
/// Narrower than this, the bar is left out and only the percentage stays.
pub const MIN_WIDTH: usize = 4;

/// Green, then yellow from 50 %, red from 80 %. Basic ANSI colors, so the
/// terminal's palette keeps them readable on light and dark backgrounds.
pub fn level_color(percent: u8) -> Color {
    match percent {
        0..=49 => Color::Green,
        50..=79 => Color::Yellow,
        _ => Color::Red,
    }
}

/// Filled and empty parts of a bar of `width` cells for `percent`. Never
/// empty above 0 % and never full below 100 %, so a small usage stays visible
/// and a full bar means the limit.
pub fn render(percent: u8, width: usize) -> (String, String) {
    let percent = percent.min(100) as usize;
    let filled = match percent {
        0 => 0,
        100 => width,
        _ => ((percent * width + 50) / 100).clamp(1, width.saturating_sub(1).max(1)),
    };
    ("━".repeat(filled), "─".repeat(width - filled))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(percent: u8, width: usize) -> String {
        let (filled, empty) = render(percent, width);
        filled + &empty
    }

    #[test]
    fn keeps_its_width() {
        for width in MIN_WIDTH..=MAX_WIDTH {
            for percent in [0, 1, 19, 50, 99, 100, 150] {
                assert_eq!(text(percent, width).chars().count(), width, "{percent}%");
            }
        }
    }

    #[test]
    fn small_and_full_usage_stay_distinct() {
        assert_eq!(text(0, 8), "────────");
        assert_eq!(text(1, 8), "━───────");
        assert_eq!(text(50, 8), "━━━━────");
        assert_eq!(text(99, 8), "━━━━━━━─");
        assert_eq!(text(100, 8), "━━━━━━━━");
    }

    #[test]
    fn color_follows_the_level() {
        assert_eq!(level_color(49), Color::Green);
        assert_eq!(level_color(50), Color::Yellow);
        assert_eq!(level_color(80), Color::Red);
    }
}
