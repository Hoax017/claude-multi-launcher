//! Interactive menu of `claude-launcher` (no argument): pick a profile to
//! start Claude Code with, or create one. Keyboard only, drawn with ratatui.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use super::bars;
use super::theme::{Theme, ACCENT, DEFAULT_THEME, THEMES};
use super::{fill, hex_rgb, parse_env_field, profiles_with_status, status_text};
use crate::i18n::CliStrings;
use crate::profiles::{
    validate_env_vars, validate_hex_color, validate_name, CreateProfileInput, Profile,
    ProfileError, ProfileStatus, ProfileStore, DEFAULT_BADGE_COLORS,
};
use crate::usage::{self, PlanUsage};

const STATUS_REFRESH: Duration = Duration::from_secs(5);

/// Runs the menu. Returns the id of the profile to start, or `None` when the
/// user quit. The terminal is restored before returning.
pub fn run(
    store: &mut ProfileStore,
    s: &'static CliStrings,
    theme: usize,
    bar_style: usize,
) -> Result<Option<String>, String> {
    let mut app = App::new(store, s);
    app.theme = theme % THEMES.len();
    app.bar_style = bar_style % bars::STYLES.len();
    let mut terminal = ratatui::init();
    let result = app.event_loop(&mut terminal);
    ratatui::restore();
    result.map_err(|e| e.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Name,
    Color,
    Env,
    ApplyDesktop,
}

const FIELDS: [Field; 4] = [Field::Name, Field::Color, Field::Env, Field::ApplyDesktop];

struct Form {
    name: String,
    /// Index in `DEFAULT_BADGE_COLORS`; equal to its length for the custom color.
    color_idx: usize,
    custom_color: String,
    env: String,
    apply_desktop: bool,
    focus: Field,
    error: Option<String>,
}

impl Form {
    fn new() -> Self {
        Self {
            name: String::new(),
            // The app's form also starts on terracotta.
            color_idx: 0,
            custom_color: "#".into(),
            env: String::new(),
            apply_desktop: false,
            focus: Field::Name,
            error: None,
        }
    }

    fn is_custom(&self) -> bool {
        self.color_idx >= DEFAULT_BADGE_COLORS.len()
    }

    fn move_focus(&mut self, delta: isize) {
        let i = FIELDS.iter().position(|f| *f == self.focus).unwrap_or(0) as isize;
        let n = FIELDS.len() as isize;
        self.focus = FIELDS[((i + delta).rem_euclid(n)) as usize];
    }

    fn cycle_color(&mut self, delta: isize) {
        let n = DEFAULT_BADGE_COLORS.len() as isize + 1;
        self.color_idx = ((self.color_idx as isize + delta).rem_euclid(n)) as usize;
    }

    /// Text edited by typing in the focused field, if any.
    fn text_mut(&mut self) -> Option<&mut String> {
        match self.focus {
            Field::Name => Some(&mut self.name),
            Field::Env => Some(&mut self.env),
            Field::Color if self.is_custom() => Some(&mut self.custom_color),
            _ => None,
        }
    }
}

enum Screen {
    List,
    Form(Form),
}

enum Action {
    None,
    Quit,
    Launch(String),
}

struct App<'a> {
    store: &'a mut ProfileStore,
    s: &'static CliStrings,
    cwd: String,
    profiles: Vec<Profile>,
    list: ListState,
    screen: Screen,
    message: Option<(String, bool)>,
    live: HashMap<String, PlanUsage>,
    live_rx: Option<Receiver<(String, PlanUsage)>>,
    last_refresh: Instant,
    /// Index in `THEMES`.
    theme: usize,
    /// Index in `bars::STYLES`.
    bar_style: usize,
}

impl<'a> App<'a> {
    fn new(store: &'a mut ProfileStore, s: &'static CliStrings) -> Self {
        let cwd = std::env::current_dir()
            .map(|d| d.display().to_string())
            .unwrap_or_default();
        let live_rx = store.settings().live_usage.then(|| start_live_usage(store.list_profiles()));
        let mut app = Self {
            store,
            s,
            cwd,
            profiles: Vec::new(),
            list: ListState::default(),
            screen: Screen::List,
            message: None,
            live: HashMap::new(),
            live_rx,
            last_refresh: Instant::now(),
            theme: DEFAULT_THEME,
            bar_style: bars::DEFAULT_BARS,
        };
        app.refresh();
        app.list.select(Some(0));
        app
    }

    fn t(&self) -> &'static Theme {
        &THEMES[self.theme]
    }

    /// Reloads profiles (created elsewhere too) and their statuses.
    fn refresh(&mut self) {
        self.store.reload_if_changed();
        self.profiles = profiles_with_status(self.store);
        self.apply_live_usage();
        self.last_refresh = Instant::now();
        let count = self.profiles.len() + 1;
        if self.list.selected().is_some_and(|i| i >= count) {
            self.list.select(Some(count - 1));
        }
    }

    /// Live usage replaces Desktop's reading when it is newer (as in the app).
    fn apply_live_usage(&mut self) {
        for p in &mut self.profiles {
            if let Some(live) = self.live.get(&p.id) {
                if p.usage.is_none_or(|u| live.sampled_at_ms >= u.sampled_at_ms) {
                    p.usage = Some(*live);
                }
            }
        }
    }

    fn event_loop(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<Option<String>> {
        loop {
            terminal.draw(|f| self.draw(f))?;
            if let Some(rx) = &self.live_rx {
                let mut changed = false;
                while let Ok((id, value)) = rx.try_recv() {
                    self.live.insert(id, value);
                    changed = true;
                }
                if changed {
                    self.apply_live_usage();
                }
            }
            if event::poll(Duration::from_millis(250))? {
                if let Event::Key(key) = event::read()? {
                    // Windows also reports key releases.
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match self.on_key(key) {
                        Action::None => {}
                        Action::Quit => return Ok(None),
                        Action::Launch(id) => return Ok(Some(id)),
                    }
                }
            }
            if matches!(self.screen, Screen::List) && self.last_refresh.elapsed() >= STATUS_REFRESH {
                self.refresh();
            }
        }
    }

    fn on_key(&mut self, key: KeyEvent) -> Action {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Action::Quit;
        }
        if matches!(self.screen, Screen::Form(_)) {
            self.on_form_key(key);
            return Action::None;
        }
        let count = self.profiles.len() + 1;
        let selected = self.list.selected().unwrap_or(0);
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return Action::Quit,
            KeyCode::Up | KeyCode::Char('k') => {
                self.list.select(Some((selected + count - 1) % count));
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.list.select(Some((selected + 1) % count));
            }
            KeyCode::Home => self.list.select(Some(0)),
            KeyCode::End => self.list.select(Some(count - 1)),
            KeyCode::Char('r') => {
                self.refresh();
                self.message = None;
            }
            KeyCode::Char('n') => self.open_form(),
            KeyCode::Char('t') => {
                self.theme = (self.theme + 1) % THEMES.len();
                self.save_appearance();
            }
            KeyCode::Char('b') => {
                self.bar_style = (self.bar_style + 1) % bars::STYLES.len();
                self.save_appearance();
            }
            KeyCode::Enter => match self.profiles.get(selected) {
                Some(p) => return Action::Launch(p.id.clone()),
                None => self.open_form(),
            },
            _ => {}
        }
        Action::None
    }

    /// Keeps the theme and bar style for the next runs.
    fn save_appearance(&mut self) {
        self.store.reload_if_changed();
        let saved = self
            .store
            .set_cli_appearance(THEMES[self.theme].id, bars::STYLES[self.bar_style]);
        self.message = saved
            .err()
            .map(|e| (fill(self.s.save_appearance_failed, &[("error", &e.to_string())]), true));
    }

    fn open_form(&mut self) {
        self.message = None;
        self.screen = Screen::Form(Form::new());
    }

    fn on_form_key(&mut self, key: KeyEvent) {
        let Screen::Form(form) = &mut self.screen else {
            return;
        };
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => {
                self.screen = Screen::List;
                return;
            }
            KeyCode::Enter => {
                self.submit_form();
                return;
            }
            KeyCode::Tab | KeyCode::Down => form.move_focus(1),
            KeyCode::BackTab | KeyCode::Up => form.move_focus(-1),
            KeyCode::Left if form.focus == Field::Color => form.cycle_color(-1),
            KeyCode::Right if form.focus == Field::Color => form.cycle_color(1),
            KeyCode::Left | KeyCode::Right | KeyCode::Char(' ')
                if form.focus == Field::ApplyDesktop =>
            {
                form.apply_desktop = !form.apply_desktop;
            }
            KeyCode::Backspace => {
                if let Some(text) = form.text_mut() {
                    text.pop();
                }
            }
            KeyCode::Char('u') if ctrl => {
                if let Some(text) = form.text_mut() {
                    text.clear();
                }
            }
            KeyCode::Char(c) if !ctrl => {
                let custom = form.focus == Field::Color;
                if let Some(text) = form.text_mut() {
                    // The custom color only takes `#` and 6 hex digits.
                    let accepted = !custom
                        || (text.chars().count() < 7 && (c.is_ascii_hexdigit() || c == '#'));
                    if accepted {
                        text.push(c);
                    }
                }
            }
            _ => {}
        }
    }

    /// Same checks as the app's form, then the same store calls.
    fn submit_form(&mut self) {
        let Screen::Form(form) = &mut self.screen else {
            return;
        };
        let s = self.s;
        let checked = (|| -> Result<(String, String, _), (Field, String)> {
            let name = validate_name(&form.name).map_err(|_| (Field::Name, s.err_name.to_string()))?;
            let color = match DEFAULT_BADGE_COLORS.get(form.color_idx) {
                Some(preset) => preset.to_string(),
                None => validate_hex_color(&form.custom_color)
                    .map_err(|_| (Field::Color, s.err_color.to_string()))?,
            };
            let env = parse_env_field(&form.env)
                .map_err(|entry| (Field::Env, fill(s.err_env_syntax, &[("entry", &entry)])))?;
            let env = validate_env_vars(env).map_err(|e| match e {
                ProfileError::InvalidEnvVar(n) => (Field::Env, fill(s.err_env_name, &[("name", &n)])),
                other => (Field::Env, other.to_string()),
            })?;
            Ok((name, color, env))
        })();
        let (name, color, env) = match checked {
            Ok(values) => values,
            Err((field, msg)) => {
                form.focus = field;
                form.error = Some(msg);
                return;
            }
        };
        let apply_desktop = form.apply_desktop;

        // Writes on top of what the app may have saved meanwhile.
        self.store.reload_if_changed();
        let created = self.store.create_profile(CreateProfileInput {
            name,
            badge_color: Some(color),
        });
        let created = match created {
            Ok(p) => p,
            Err(e) => {
                form.error = Some(e.to_string());
                return;
            }
        };
        if !env.is_empty() || apply_desktop {
            if let Err(e) = self.store.set_profile_env(&created.id, env, apply_desktop) {
                self.message = Some((e.to_string(), true));
            }
        }
        self.screen = Screen::List;
        self.refresh();
        let idx = self.profiles.iter().position(|p| p.id == created.id);
        self.list.select(idx.or(Some(0)));
        if self.message.is_none() {
            self.message = Some((fill(s.tui_created, &[("name", &created.name)]), false));
        }
    }

    // ---- Drawing --------------------------------------------------------

    fn draw(&mut self, frame: &mut Frame) {
        let [header, body, message, keys] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(3),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let t = self.t();
        let title = vec![
            Line::from(vec![
                Span::styled("✻ ", t.accent),
                Span::styled("Claude Launcher", t.strong),
                Span::styled(format!("  v{}", env!("CARGO_PKG_VERSION")), t.muted),
                Span::styled(
                    format!(
                        "   {}: {} (t) · {}: {} (b)",
                        self.s.tui_theme,
                        self.s.theme_names[self.theme],
                        self.s.tui_bars,
                        self.s.bar_names[self.bar_style]
                    ),
                    t.muted,
                ),
            ]),
            Line::from(vec![
                Span::styled(format!("{}: ", self.s.tui_folder), t.muted),
                Span::raw(&self.cwd),
            ]),
        ];
        frame.render_widget(Paragraph::new(title), header);

        let hint = match &self.screen {
            Screen::List => self.s.tui_keys,
            Screen::Form(_) => self.s.form_keys,
        };
        frame.render_widget(Paragraph::new(Span::styled(hint, t.muted)), keys);

        match &self.screen {
            Screen::List => {
                let msg = match &self.message {
                    Some((text, true)) => Line::from(Span::styled(text.as_str(), t.error)),
                    Some((text, false)) => Line::from(Span::styled(text.as_str(), t.success)),
                    None if self.profiles.is_empty() => {
                        Line::from(Span::styled(self.s.tui_empty, t.muted))
                    }
                    None => Line::default(),
                };
                frame.render_widget(Paragraph::new(msg), message);
                let list = self.profile_list(body.width as usize);
                frame.render_stateful_widget(list, body, &mut self.list);
            }
            Screen::Form(form) => {
                let error = form
                    .error
                    .as_deref()
                    .map(|e| Line::from(Span::styled(e, t.error)))
                    .unwrap_or_default();
                frame.render_widget(Paragraph::new(error), message);
                frame.render_widget(self.form_view(form), body);
            }
        }
    }

    /// Profiles with aligned columns. The selection only reverses the name:
    /// a style spread over the whole row made Windows Terminal draw the next
    /// line (the email) at the end of the selected one.
    fn profile_list(&self, width: usize) -> List<'static> {
        let s = self.s;
        let t = self.t();
        let selected = self.list.selected();
        let name_w = self.profiles.iter().map(|p| text_width(&p.name)).max().unwrap_or(0);
        let statuses: Vec<String> = self.profiles.iter().map(|p| status_text(p, s)).collect();
        let status_w = statuses.iter().map(|x| text_width(x)).max().unwrap_or(0);
        let mut items: Vec<ListItem> = self
            .profiles
            .iter()
            .zip(statuses)
            .enumerate()
            .map(|(i, (p, status))| {
                let running = matches!(p.status, ProfileStatus::Running { .. }) || p.cli_running;
                let name_style = if selected == Some(i) {
                    t.strong.patch(t.selection)
                } else {
                    t.strong
                };
                let mut first = vec![
                    Span::styled("● ", badge_style(t, &p.badge_color)),
                    Span::styled(p.name.clone(), name_style),
                    Span::raw(" ".repeat(name_w - text_width(&p.name) + 2)),
                    Span::styled(status.clone(), if running { t.running } else { t.muted }),
                ];
                if let Some(u) = p.usage {
                    first.push(Span::raw(" ".repeat(status_w - text_width(&status) + 2)));
                    // Room left once the highlight symbol is drawn; the bars
                    // shrink, then go, before the text is cut.
                    let fixed = Line::from(first.clone()).width() + 2;
                    let mut bar_w = bars::MAX_WIDTH;
                    let usage = loop {
                        let spans = self.usage_spans(u, bar_w);
                        let used = fixed + Line::from(spans.clone()).width();
                        if used <= width || bar_w == 0 {
                            break spans;
                        }
                        bar_w = if bar_w > bars::MIN_WIDTH { bar_w - 1 } else { 0 };
                    };
                    first.extend(usage);
                }
                let mut lines = vec![Line::from(first)];
                if let Some(account) = &p.cli_account {
                    lines.push(Line::from(Span::styled(format!("  {}", account.email), t.muted)));
                }
                ListItem::new(lines)
            })
            .collect();
        let new_style = if selected == Some(self.profiles.len()) {
            t.accent.patch(t.selection)
        } else {
            t.accent
        };
        items.push(ListItem::new(Line::from(Span::styled(s.tui_new_profile, new_style))));
        List::new(items).highlight_symbol("❯ ")
    }

    /// "5 h ███░░░░░ 19%   7 j ██████░░ 35%"; `bar_w` 0 leaves the bars out.
    fn usage_spans(&self, u: PlanUsage, bar_w: usize) -> Vec<Span<'static>> {
        let t = self.t();
        let mut spans = Vec::new();
        for (i, (label, percent)) in [(self.s.five_hours, u.five_hour), (self.s.seven_days, u.seven_day)]
            .into_iter()
            .enumerate()
        {
            if i > 0 {
                spans.push(Span::raw("   "));
            }
            spans.push(Span::styled(format!("{label} "), t.muted));
            if bar_w > 0 {
                let bar = bars::render(self.bar_style, percent, bar_w);
                let fill = if t.badge_colors {
                    Style::new().fg(bars::level_color(percent))
                } else {
                    Style::new()
                };
                spans.push(Span::raw(bar.open));
                spans.push(Span::styled(bar.filled, fill));
                spans.push(Span::styled(bar.empty, t.muted));
                spans.push(Span::raw(bar.close));
                spans.push(Span::raw(" "));
            }
            spans.push(Span::raw(format!("{percent:>3}%")));
        }
        spans
    }

    fn form_view(&self, form: &Form) -> Paragraph<'static> {
        let s = self.s;
        let t = self.t();
        let label = |field: Field, text: &str| -> Vec<Span<'static>> {
            let focused = form.focus == field;
            let marker = if focused { "❯ " } else { "  " };
            let style = if focused {
                t.accent.add_modifier(Modifier::BOLD)
            } else {
                Style::new()
            };
            vec![
                Span::styled(marker.to_string(), t.accent),
                Span::styled(format!("{text:<12}"), style),
            ]
        };
        let input = |field: Field, value: &str, placeholder: &str| -> Vec<Span<'static>> {
            let focused = form.focus == field;
            let mut spans = Vec::new();
            if value.is_empty() && !focused {
                spans.push(Span::styled(placeholder.to_string(), t.muted));
            } else {
                spans.push(Span::raw(value.to_string()));
            }
            if focused {
                spans.push(Span::styled("█", t.accent));
                if value.is_empty() {
                    spans.push(Span::styled(format!(" {placeholder}"), t.muted));
                }
            }
            spans
        };

        let mut name = label(Field::Name, s.form_name);
        name.extend(input(Field::Name, &form.name, ""));

        let mut color = label(Field::Color, s.form_color);
        for (i, hex) in DEFAULT_BADGE_COLORS.iter().enumerate() {
            let dot = Span::styled("●", badge_style(t, hex));
            if form.color_idx == i {
                color.extend(["[".bold(), dot, "]".bold()]);
            } else {
                color.extend([Span::raw(" "), dot, Span::raw(" ")]);
            }
        }
        color.push(Span::raw("  "));
        if form.is_custom() {
            let preview = hex_rgb(&form.custom_color)
                .map(|(r, g, b)| {
                    let style = if t.badge_colors {
                        Style::new().fg(Color::Rgb(r, g, b))
                    } else {
                        Style::new()
                    };
                    Span::styled("● ", style)
                })
                .unwrap_or_else(|| Span::raw("  "));
            color.push(preview);
            color.push(format!("{} ", s.form_custom).bold());
            color.extend(input(Field::Color, &form.custom_color, ""));
        } else {
            color.push(Span::styled(format!("{} #…", s.form_custom), t.muted));
        }

        let mut env = label(Field::Env, s.form_env);
        env.extend(input(Field::Env, &form.env, s.form_env_placeholder));

        let mut apply = label(Field::ApplyDesktop, "");
        apply.truncate(1);
        apply.push(Span::raw(if form.apply_desktop { "[x] " } else { "[ ] " }));
        apply.push(Span::raw(s.form_apply_desktop));

        let lines = vec![
            Line::default(),
            Line::from(name),
            Line::default(),
            Line::from(color),
            Line::default(),
            Line::from(env),
            Line::default(),
            Line::from(apply),
        ];
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .border_style(t.accent)
                    .title(format!(" {} ", s.form_title).bold()),
            )
    }
}

fn badge_color(hex: &str) -> Color {
    hex_rgb(hex)
        .map(|(r, g, b)| Color::Rgb(r, g, b))
        .unwrap_or(ACCENT)
}

fn text_width(text: &str) -> usize {
    Line::from(text).width()
}

/// Badge dot: the profile's color, or plain text in a colorless theme.
fn badge_style(t: &Theme, hex: &str) -> Style {
    if t.badge_colors {
        Style::new().fg(badge_color(hex))
    } else {
        Style::new()
    }
}

/// Opt-in live usage (Settings of the app): asked once per profile in the
/// background, with the profile's own CLI token, as the app does.
fn start_live_usage(profiles: &[Profile]) -> Receiver<(String, PlanUsage)> {
    let (tx, rx) = mpsc::channel();
    let targets: Vec<(String, std::path::PathBuf)> = profiles
        .iter()
        .map(|p| (p.id.clone(), p.claude_config_dir.clone()))
        .collect();
    std::thread::spawn(move || {
        for (id, config_dir) in targets {
            let live = usage::cli_access_token(&config_dir)
                .and_then(|token| usage::fetch_live_usage(&token).ok());
            if let Some(value) = live {
                if tx.send((id, value)).is_err() {
                    return;
                }
            }
        }
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::cli_strings;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn temp_store(label: &str) -> (ProfileStore, std::path::PathBuf) {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("claude-launcher-tui-{label}-{nanos}"));
        (ProfileStore::load_from_base_dir(dir.clone()).unwrap(), dir)
    }

    fn press(app: &mut App, code: KeyCode) -> Action {
        app.on_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn type_text(app: &mut App, text: &str) {
        for c in text.chars() {
            press(app, KeyCode::Char(c));
        }
    }

    fn screen_text(app: &mut App) -> String {
        let mut terminal = Terminal::new(TestBackend::new(100, 20)).unwrap();
        terminal.draw(|f| app.draw(f)).unwrap();
        let buffer = terminal.backend().buffer().clone();
        buffer
            .content()
            .chunks(buffer.area.width as usize)
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn lists_profiles_and_starts_the_selected_one() {
        let (mut store, dir) = temp_store("list");
        store
            .create_profile(CreateProfileInput { name: "Perso".into(), badge_color: None })
            .unwrap();
        let s = cli_strings("en");
        let mut app = App::new(&mut store, s);
        let text = screen_text(&mut app);
        assert!(text.contains("Perso"), "{text}");
        assert!(text.contains(s.tui_new_profile), "{text}");
        assert!(text.contains("closed"), "{text}");
        match press(&mut app, KeyCode::Enter) {
            Action::Launch(id) => assert_eq!(id, "perso"),
            _ => panic!("expected a launch"),
        }
        // Down to "+ New profile", Enter opens the form, Esc goes back.
        press(&mut app, KeyCode::Down);
        assert!(matches!(press(&mut app, KeyCode::Enter), Action::None));
        assert!(matches!(app.screen, Screen::Form(_)));
        press(&mut app, KeyCode::Esc);
        assert!(matches!(app.screen, Screen::List));
        assert!(matches!(press(&mut app, KeyCode::Char('q')), Action::Quit));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn t_cycles_themes_and_shows_the_name() {
        let (mut store, dir) = temp_store("theme");
        let mut app = App::new(&mut store, cli_strings("fr"));
        let s = cli_strings("fr");
        assert!(screen_text(&mut app).contains("Thème: Sobre (t) · Barres: Fines (b)"));
        for n in 1..=THEMES.len() {
            press(&mut app, KeyCode::Char('t'));
            let name = s.theme_names[(DEFAULT_THEME + n) % THEMES.len()];
            let text = screen_text(&mut app);
            assert!(text.contains(&format!("Thème: {name}")), "{text}");
        }
        assert_eq!(app.theme, DEFAULT_THEME);
        press(&mut app, KeyCode::Char('t'));
        for n in 1..=bars::STYLES.len() {
            press(&mut app, KeyCode::Char('b'));
            let name = s.bar_names[(bars::DEFAULT_BARS + n) % bars::STYLES.len()];
            assert!(screen_text(&mut app).contains(&format!("Barres: {name}")));
        }
        press(&mut app, KeyCode::Char('b'));
        drop(app);
        // The choice is saved for the next runs, and survives a settings
        // update from the app, which does not send it.
        let reloaded = ProfileStore::load_from_base_dir(dir.clone()).unwrap();
        assert_eq!(reloaded.settings().cli_theme.as_deref(), Some("contrast"));
        assert_eq!(reloaded.settings().cli_bars.as_deref(), Some("precise"));
        let mut from_app = reloaded.settings().clone();
        from_app.cli_theme = None;
        from_app.cli_bars = None;
        store.update_settings(from_app).unwrap();
        assert_eq!(store.settings().cli_theme.as_deref(), Some("contrast"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn usage_bars_shrink_before_the_text_is_cut() {
        let (mut store, dir) = temp_store("bars");
        store
            .create_profile(CreateProfileInput { name: "Planity".into(), badge_color: None })
            .unwrap();
        let mut app = App::new(&mut store, cli_strings("fr"));
        app.profiles[0].usage = Some(PlanUsage {
            five_hour: 19,
            seven_day: 35,
            sampled_at_ms: 0,
            live: false,
            five_hour_resets_at_ms: None,
            seven_day_resets_at_ms: None,
        });
        app.profiles[0].cli_account = Some(crate::account::AccountInfo {
            email: "someone@example.com".into(),
            organization_name: None,
        });
        let row = |app: &mut App, width: u16| {
            let mut terminal = Terminal::new(TestBackend::new(width, 12)).unwrap();
            terminal.draw(|f| app.draw(f)).unwrap();
            let buffer = terminal.backend().buffer().clone();
            let rows: Vec<String> = buffer
                .content()
                .chunks(width as usize)
                .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
                .collect();
            (rows[3].trim_end().to_string(), rows[4].trim_end().to_string())
        };
        let (wide, email) = row(&mut app, 100);
        assert!(wide.contains("5 h ━━────────  19%"), "{wide}");
        assert!(wide.contains("7 j ━━━━──────  35%"), "{wide}");
        // The email stays on its own line under the selected profile.
        assert_eq!(email, "    someone@example.com");
        let (narrow, _) = row(&mut app, 60);
        assert!(narrow.ends_with("35%"), "{narrow}");
        let (tiny, _) = row(&mut app, 44);
        assert!(!tiny.contains('━') && tiny.ends_with("35%"), "{tiny}");
        drop(app);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn creates_a_profile_with_color_and_env() {
        let (mut store, dir) = temp_store("create");
        let s = cli_strings("fr");
        let mut app = App::new(&mut store, s);
        press(&mut app, KeyCode::Char('n'));
        assert!(screen_text(&mut app).contains(s.form_title));
        type_text(&mut app, "Équipe A");
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Right); // second preset
        press(&mut app, KeyCode::Tab);
        type_text(&mut app, "FOO=1; BAR = deux mots");
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Char(' ')); // apply to Desktop
        press(&mut app, KeyCode::Enter);

        assert!(matches!(app.screen, Screen::List));
        let text = screen_text(&mut app);
        assert!(text.contains("Équipe A"), "{text}");
        drop(app);
        let p = &store.list_profiles()[0];
        assert_eq!(p.name, "Équipe A");
        assert_eq!(p.id, "equipe-a");
        assert_eq!(p.badge_color, DEFAULT_BADGE_COLORS[1]);
        assert_eq!(p.env_vars.get("FOO").map(String::as_str), Some("1"));
        assert_eq!(p.env_vars.get("BAR").map(String::as_str), Some("deux mots"));
        assert!(p.env_apply_to_desktop);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn form_validation_matches_the_app() {
        let (mut store, dir) = temp_store("validate");
        let s = cli_strings("en");
        let mut app = App::new(&mut store, s);
        press(&mut app, KeyCode::Char('n'));

        press(&mut app, KeyCode::Enter);
        let error = |app: &App| match &app.screen {
            Screen::Form(f) => f.error.clone(),
            Screen::List => None,
        };
        assert_eq!(error(&app).as_deref(), Some(s.err_name));

        type_text(&mut app, "Work");
        press(&mut app, KeyCode::Tab);
        // Custom color is the last choice, left of the first preset.
        press(&mut app, KeyCode::Left);
        type_text(&mut app, "12zz");
        press(&mut app, KeyCode::Enter);
        assert_eq!(error(&app).as_deref(), Some(s.err_color));

        type_text(&mut app, "3456");
        press(&mut app, KeyCode::Tab);
        type_text(&mut app, "1BAD=x");
        press(&mut app, KeyCode::Enter);
        assert_eq!(
            error(&app),
            Some(fill(s.err_env_name, &[("name", "1BAD")]))
        );
        for _ in 0..6 {
            press(&mut app, KeyCode::Backspace);
        }
        type_text(&mut app, "oops");
        press(&mut app, KeyCode::Enter);
        assert_eq!(error(&app), Some(fill(s.err_env_syntax, &[("entry", "oops")])));
        assert!(app.store.list_profiles().is_empty());

        press(&mut app, KeyCode::Backspace);
        press(&mut app, KeyCode::Backspace);
        press(&mut app, KeyCode::Backspace);
        press(&mut app, KeyCode::Backspace);
        press(&mut app, KeyCode::Enter);
        assert!(matches!(app.screen, Screen::List));
        drop(app);
        assert_eq!(store.list_profiles()[0].badge_color, "#123456");
        let _ = std::fs::remove_dir_all(dir);
    }
}
