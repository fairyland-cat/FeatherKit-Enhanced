//! Settings: a modal card over the window (Winc's settings panel).
//!
//! Left: a search field and the list of pages. Right: `Settings › Page` with a close button,
//! then the page's groups — a faint caption above a tinted block, one setting per row, the name
//! (and a description) on the left and the control on the right. Typing in the search field
//! lists every matching setting across all pages.

use cpui::{Appearance, Color, CursorIcon, IconName, Ui, t};
use featherkit_core::update::{GITHUB_RELEASES_URL, GITHUB_REPO_URL};

use crate::i18n;
use crate::settings::{AppearancePref, Settings};
use crate::shell::{brand_icon, update_dialog, window_chrome};
use crate::theme::{self, DarkTheme, LightTheme, RADIUS_PANEL, ThemeSwatch};
use crate::updater::{DownloadPhase, UpdateManager, UpdateState};
use crate::widgets::{self as w, ModalPlace, ModalSpec};

/// Card size, as Winc's settings panel.
const CARD_W: f32 = 800.0;
const CARD_H: f32 = 580.0;
/// Width of the page list.
const NAV_W: f32 = 200.0;
/// Height of the title row on the right.
const HEADER_H: f32 = 52.0;
/// Horizontal padding of the page body.
const PAD: f32 = 20.0;

/// Events emitted by the Settings panel.
#[derive(Debug, Clone, Copy, Default)]
pub struct SettingsEvents {
    /// Any setting value changed and should be saved.
    pub changed: bool,
    /// Window chrome preference changed (frameless <-> system title bar).
    pub chrome_changed: bool,
    /// User asked to view the first-run setup again.
    pub replay_welcome: bool,
    /// User clicked "Check Now" to query GitHub Releases.
    pub check_updates: bool,
    /// User clicked "View Update" or "View Progress" to open the update modal.
    pub open_update_dialog: bool,
    /// User clicked "Install & Restart" after an update finished downloading.
    pub apply_update: bool,
}

/// Pages of the Settings panel.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Section {
    #[default]
    General,
    Appearance,
    Data,
    Shortcuts,
    Updates,
    About,
}

impl Section {
    const ALL: [Section; 6] = [
        Section::General,
        Section::Appearance,
        Section::Data,
        Section::Shortcuts,
        Section::Updates,
        Section::About,
    ];

    /// The page at `index` in display order (clamped to the last page).
    pub fn from_index(index: usize) -> Section {
        Section::ALL[index.min(Section::ALL.len() - 1)]
    }

    const fn title_id(self) -> &'static str {
        match self {
            Section::General => "settings-page-general",
            Section::Appearance => "settings-sec-appearance",
            Section::Data => "settings-sec-data",
            Section::Shortcuts => "settings-page-shortcuts",
            Section::Updates => "settings-sec-updates",
            Section::About => "settings-sec-about",
        }
    }

    fn title(self) -> cpui::i18n::Message<'static> {
        i18n::msg(self.title_id())
    }

    fn icon(self) -> IconName {
        match self {
            Section::General => IconName::Settings,
            Section::Appearance => IconName::Contrast,
            Section::Data => IconName::Database,
            Section::Shortcuts => IconName::Keyboard,
            Section::Updates => IconName::Download,
            Section::About => IconName::Info,
        }
    }
}

/// Navigation state of the panel, kept across openings.
#[derive(Debug, Default)]
pub struct SettingsView {
    pub section: Section,
    pub query: String,
}

/// One setting row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    Language,
    SmartDetect,
    DetectStartup,
    ShowRecent,
    AlwaysOnTop,
    Mode,
    LightTheme,
    DarkTheme,
    FontSize,
    Compact,
    SyntaxHighlight,
    WindowFrame,
    ClearRecent,
    ClearFavorites,
    ConfigFolder,
    UpdateCheck,
    UpdateStartup,
    ReplayWelcome,
    Links,
}

/// A captioned group of rows on one page.
struct Group {
    section: Section,
    title: &'static str,
    rows: &'static [Row],
}

const GROUPS: &[Group] = &[
    Group {
        section: Section::General,
        title: "settings-sec-language",
        rows: &[Row::Language],
    },
    Group {
        section: Section::General,
        title: "settings-sec-behavior",
        rows: &[
            Row::SmartDetect,
            Row::DetectStartup,
            Row::ShowRecent,
            Row::AlwaysOnTop,
        ],
    },
    Group {
        section: Section::Appearance,
        title: "settings-group-theme",
        rows: &[Row::Mode, Row::LightTheme, Row::DarkTheme],
    },
    Group {
        section: Section::Appearance,
        title: "settings-group-interface",
        rows: &[
            Row::FontSize,
            Row::Compact,
            Row::SyntaxHighlight,
            Row::WindowFrame,
        ],
    },
    Group {
        section: Section::Data,
        title: "settings-sec-data",
        rows: &[Row::ClearRecent, Row::ClearFavorites, Row::ConfigFolder],
    },
    Group {
        section: Section::Updates,
        title: "settings-sec-updates",
        rows: &[Row::UpdateCheck, Row::UpdateStartup],
    },
    Group {
        section: Section::About,
        title: "settings-group-more",
        rows: &[Row::Links, Row::ReplayWelcome],
    },
];

/// Keyboard shortcuts listed on the Shortcuts page: `(label id, keys)`.
const SHORTCUTS: &[(&str, &str)] = &[
    ("app-search-dialog-title", "Ctrl K"),
    ("app-settings", "Ctrl ,"),
    ("app-home", "Alt Home"),
    ("shortcut-copy-output", "Ctrl Shift C"),
    ("shortcut-smart-paste", "Ctrl Shift V"),
    ("app-pin-off", "Ctrl Shift T"),
    ("shortcut-toggle-sidebar", "Ctrl B"),
    ("app-tab-close", "Ctrl W"),
    ("shortcut-reopen-tab", "Ctrl Shift R"),
    ("shortcut-next-tab", "Ctrl Tab"),
    ("shortcut-prev-tab", "Ctrl Shift Tab"),
    ("shortcut-tab-number", "Ctrl 1–9"),
];

fn row_title(row: Row) -> &'static str {
    match row {
        Row::Language => "settings-language",
        Row::SmartDetect => "settings-smart-detect",
        Row::DetectStartup => "settings-detect-startup",
        Row::ShowRecent => "settings-show-recent",
        Row::AlwaysOnTop => "settings-always-on-top",
        Row::Mode => "settings-theme",
        Row::LightTheme => "settings-light-theme",
        Row::DarkTheme => "settings-dark-theme",
        Row::FontSize => "settings-font-size",
        Row::Compact => "settings-compact",
        Row::SyntaxHighlight => "settings-syntax-highlight",
        Row::WindowFrame => "settings-window-frame",
        Row::ClearRecent => "settings-clear-recent",
        Row::ClearFavorites => "settings-clear-favorites",
        Row::ConfigFolder => "settings-open-config",
        Row::UpdateCheck => "settings-update-title",
        Row::UpdateStartup => "settings-update-startup",
        Row::ReplayWelcome => "settings-replay-welcome",
        Row::Links => "settings-links",
    }
}

fn row_desc(row: Row, settings: &Settings, updater: &UpdateManager) -> Option<String> {
    let id = match row {
        Row::Language => "settings-language-desc",
        Row::SmartDetect => "settings-smart-detect-desc",
        Row::DetectStartup => "settings-detect-startup-desc",
        Row::ShowRecent => "settings-show-recent-desc",
        Row::AlwaysOnTop => "settings-always-on-top-desc",
        Row::Mode => "settings-theme-desc",
        Row::LightTheme | Row::DarkTheme | Row::Links => return None,
        Row::FontSize => {
            let size = settings.font_size.round() as u32;
            return Some(t!("settings-font-size-desc", size = size).to_string());
        }
        Row::Compact => "settings-compact-desc",
        Row::SyntaxHighlight => "settings-syntax-highlight-desc",
        Row::WindowFrame => "settings-window-frame-desc",
        Row::ClearRecent => "settings-clear-recent-desc",
        Row::ClearFavorites => "settings-clear-favorites-desc",
        Row::ConfigFolder => "settings-open-config-desc",
        Row::UpdateCheck => return Some(update_status(updater)),
        Row::UpdateStartup => "settings-update-startup-desc",
        Row::ReplayWelcome => "settings-replay-welcome-desc",
    };
    Some(i18n::msg(id).to_string())
}

/// Whether a row is shown on this platform.
fn row_available(row: Row) -> bool {
    row != Row::WindowFrame || window_chrome::supports_frameless()
}

/// Whether `row` matches the lowercase search `query`.
fn row_matches(row: Row, query: &str, settings: &Settings, updater: &UpdateManager) -> bool {
    let title = i18n::msg(row_title(row)).to_string().to_lowercase();
    title.contains(query)
        || row_desc(row, settings, updater).is_some_and(|d| d.to_lowercase().contains(query))
}

/// Resolves the system's preferred supported language tag (`zh-CN` or `en-US`).
pub fn resolve_system_language() -> &'static str {
    for tag in cpui::preferred_languages() {
        let lower = tag.to_ascii_lowercase();
        if lower.starts_with("zh") {
            return "zh-CN";
        }
        if lower.starts_with("en") {
            return "en-US";
        }
    }
    "en-US"
}

/// Applies a language choice (`0` system, `1` English, `2` Chinese) to settings and the UI.
pub fn apply_language(ui: &mut Ui<'_>, settings: &mut Settings, choice: u8) {
    settings.language = match choice {
        1 => Some("en-US".to_owned()),
        2 => Some("zh-CN".to_owned()),
        _ => None,
    };
    let tag = settings
        .language
        .as_deref()
        .unwrap_or_else(|| resolve_system_language());
    ui.set_language(tag);
    ui.set_title(t!("app-title"));
}

/// Current language choice index for [`apply_language`].
pub fn language_choice(settings: &Settings) -> u8 {
    match settings.language.as_deref() {
        Some("en-US") => 1,
        Some("zh-CN") => 2,
        _ => 0,
    }
}

/// Draws the language select bound to `settings`; returns `true` when it changed.
pub fn language_select(ui: &mut Ui<'_>, settings: &mut Settings) -> bool {
    let mut choice = language_choice(settings);
    let options = [
        (0u8, t!("settings-language-system").to_string()),
        (1u8, "English".to_owned()),
        (2u8, "简体中文".to_owned()),
    ];
    if ui.select(&mut choice, &options).w(150).changed() {
        apply_language(ui, settings, choice);
        return true;
    }
    false
}

/// Draws the appearance segmented control; returns `true` when it changed.
pub fn appearance_tabs(ui: &mut Ui<'_>, settings: &mut Settings) -> bool {
    let choices = [
        (AppearancePref::System, t!("settings-theme-system")),
        (AppearancePref::Light, t!("settings-theme-light")),
        (AppearancePref::Dark, t!("settings-theme-dark")),
    ];
    if ui.tabs(&mut settings.appearance, &choices).changed() {
        ui.set_appearance(Appearance::from(settings.appearance));
        return true;
    }
    false
}

/// Draws the light-theme tiles; returns `true` when the choice changed.
pub fn light_theme_tiles(ui: &mut Ui<'_>, settings: &mut Settings) -> bool {
    let mut changed = false;
    ui.row().gap(10).children(|ui| {
        for theme in LightTheme::ALL {
            let on = settings.light_theme == theme;
            ui.key(("light-theme", theme.label_id()), |ui| {
                if theme_tile(ui, theme.swatch(), i18n::msg(theme.label_id()), on) && !on {
                    settings.light_theme = theme;
                    changed = true;
                }
            });
        }
    });
    changed
}

/// Draws the dark-theme tiles; returns `true` when the choice changed.
pub fn dark_theme_tiles(ui: &mut Ui<'_>, settings: &mut Settings) -> bool {
    let mut changed = false;
    ui.row().gap(10).children(|ui| {
        for theme in DarkTheme::ALL {
            let on = settings.dark_theme == theme;
            ui.key(("dark-theme", theme.label_id()), |ui| {
                if theme_tile(ui, theme.swatch(), i18n::msg(theme.label_id()), on) && !on {
                    settings.dark_theme = theme;
                    changed = true;
                }
            });
        }
    });
    changed
}

/// A miniature window in a theme's colors with its name under it; returns `true` when clicked.
fn theme_tile(ui: &mut Ui<'_>, s: ThemeSwatch, name: impl std::fmt::Display, on: bool) -> bool {
    let t = ui.theme();
    let ring = if on { t.accent } else { t.border };
    let (_, resp) = ui
        .column()
        .gap(4)
        .items_center()
        .children_with_response(|ui| {
            ui.row()
                .size(72, 48)
                .p(4)
                .gap(3)
                .items_stretch()
                .bg(s.frame)
                .rounded(7)
                .border(if on { 2 } else { 1 }, ring)
                .children(|ui| {
                    ui.column()
                        .w(16)
                        .h_fill()
                        .bg(s.card)
                        .rounded(3)
                        .children(|_| {});
                    ui.column()
                        .w_fill()
                        .h_fill()
                        .p(4)
                        .gap(3)
                        .bg(s.card)
                        .rounded(3)
                        .children(|ui| {
                            ui.row().w(20).h(4).bg(s.accent).rounded(2).children(|_| {});
                            line(ui, s.line, 30.0);
                            line(ui, s.line, 22.0);
                        });
                });
            let color = if on { t.foreground } else { t.muted_foreground };
            ui.text(name).text_sm().text_color(color);
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp.clicked()
}

fn line(ui: &mut Ui<'_>, color: Color, width: f32) {
    ui.row().w(width).h(2).bg(color).rounded(1).children(|_| {});
}

/// Draws the Settings panel while `open` and returns emitted interaction events.
pub fn show(
    ui: &mut Ui<'_>,
    open: &mut bool,
    view: &mut SettingsView,
    settings: &mut Settings,
    updater: &UpdateManager,
) -> SettingsEvents {
    let mut ev = SettingsEvents::default();
    let mut retheme = false;
    let mut close = false;
    let spec = ModalSpec {
        width: CARD_W,
        height: Some(CARD_H),
        place: ModalPlace::Center,
        dim: 2.0,
    };

    w::modal(ui, ("settings", "panel"), open, spec, |ui| {
        let nav_bg = theme::group_bg(&ui.theme());
        let nav_top = (HEADER_H - ui.theme().control_height) / 2.0;
        // The card is tinted like the page list; the page itself is a rounded surface on it, so
        // both columns keep the card's rounded corners (clipping is rectangular).
        let surface = ui.theme().surface;
        ui.row()
            .fill()
            .items_stretch()
            .bg(nav_bg)
            .rounded(RADIUS_PANEL)
            .children(|ui| {
                ui.column()
                    .w(NAV_W)
                    .h_fill()
                    .px(8)
                    .pt(nav_top)
                    .gap(8)
                    .children(|ui| nav(ui, view));

                ui.column()
                    .fill()
                    .bg(surface)
                    .rounded(RADIUS_PANEL)
                    .children(|ui| {
                        if header(ui, view) {
                            close = true;
                        }
                        ui.scroll().fill().px(PAD).pb(24).gap(18).children(|ui| {
                            body(ui, view, settings, updater, &mut ev, &mut retheme)
                        });
                    });
            });
    });
    if close {
        *open = false;
    }

    let confirmed = ui
        .alert_dialog(
            ("settings", "clear-favorites"),
            t!("settings-clear-favorites-confirm"),
        )
        .description(t!("settings-clear-favorites-confirm-desc"))
        .confirm(t!("common-clear"))
        .danger()
        .confirmed();
    if confirmed {
        settings.favorites.clear();
        ui.toast(t!("settings-clear-favorites-done")).success();
        ev.changed = true;
    }

    if retheme {
        let (light, dark) = theme::build_themes(settings);
        ui.set_themes(light, dark);
    }

    ev
}

fn nav(ui: &mut Ui<'_>, view: &mut SettingsView) {
    ui.text_input(&mut view.query)
        .icon(IconName::Search)
        .placeholder(t!("settings-search-placeholder"))
        .clearable()
        .w_fill();
    let searching = !view.query.trim().is_empty();
    ui.column().w_fill().gap(4).children(|ui| {
        for section in Section::ALL {
            // While searching, results span all pages: no page is marked current.
            let mut current = if searching { None } else { Some(view.section) };
            let changed = ui
                .sidebar_item(&mut current, Some(section), section.title())
                .icon(section.icon())
                .changed();
            if changed {
                view.section = section;
                view.query.clear();
            }
        }
    });
}

/// Title row: `Settings › Page` and the close button. Returns `true` when closed.
fn header(ui: &mut Ui<'_>, view: &SettingsView) -> bool {
    let t = ui.theme();
    let dim = theme::text_dim(&t);
    let searching = !view.query.trim().is_empty();
    let mut close = false;
    ui.row()
        .w_fill()
        .h(HEADER_H)
        .pl(PAD)
        .pr(12)
        .gap(8)
        .items_center()
        .children(|ui| {
            ui.text(t!("settings-title")).muted();
            ui.icon(IconName::ChevronRight).size(11).text_color(dim);
            if searching {
                ui.text(t!("settings-search-results")).w_fill().truncate();
            } else {
                ui.text(view.section.title()).w_fill().truncate();
            }
            close = ui
                .button(t!("common-close"))
                .ghost()
                .icon(IconName::Close)
                .icon_only()
                .tooltip(t!("common-close"))
                .clicked();
        });
    close
}

fn body(
    ui: &mut Ui<'_>,
    view: &SettingsView,
    settings: &mut Settings,
    updater: &UpdateManager,
    ev: &mut SettingsEvents,
    retheme: &mut bool,
) {
    let query = view.query.trim().to_lowercase();
    let searching = !query.is_empty();

    if !searching && view.section == Section::About {
        product(ui);
    }
    if !searching && view.section == Section::Shortcuts {
        shortcuts(ui);
        return;
    }

    let mut any = false;
    for group in GROUPS {
        if !searching && group.section != view.section {
            continue;
        }
        let rows: Vec<Row> = group
            .rows
            .iter()
            .copied()
            .filter(|&r| row_available(r))
            .filter(|&r| !searching || row_matches(r, &query, settings, updater))
            .collect();
        if rows.is_empty() {
            continue;
        }
        any = true;
        // A caption that only repeats the page title is left out (search results keep it).
        let captioned = searching || group.title != group.section.title_id();
        ui.key(("settings-group", group.title), |ui| {
            let rows_ui = |ui: &mut Ui<'_>| {
                for row in rows {
                    ui.key(("settings-row", row_title(row)), |ui| {
                        setting_row(ui, row, settings, updater, ev, retheme);
                    });
                }
            };
            if captioned {
                w::group_section(ui, i18n::msg(group.title), rows_ui);
            } else {
                w::group(ui, rows_ui);
            }
        });
    }

    if searching && !any {
        ui.row().px(4).children(|ui| {
            ui.text(t!("settings-search-empty")).muted();
        });
    }
    if !searching && view.section == Section::About {
        let dim = theme::text_dim(&ui.theme());
        ui.text(t!("settings-about-thanks"))
            .text_sm()
            .text_color(dim)
            .w_fill()
            .text_align(cpui::Align::Center);
    }
}

/// One row: name and description on the left, the control on the right. Theme rows put their
/// tiles under the name.
fn setting_row(
    ui: &mut Ui<'_>,
    row: Row,
    settings: &mut Settings,
    updater: &UpdateManager,
    ev: &mut SettingsEvents,
    retheme: &mut bool,
) {
    w::page::enter_group_row(ui);
    let desc = row_desc(row, settings, updater);
    let tall = desc.is_some();
    let disabled = row == Row::DetectStartup && !settings.smart_detect;
    ui.row()
        .w_fill()
        .min_h(if tall { 54 } else { 44 })
        .px(14)
        .py(8)
        .gap(16)
        .items_center()
        .disabled(disabled)
        .children(|ui| {
            ui.column().w_fill().gap(1).children(|ui| {
                ui.text(i18n::msg(row_title(row)));
                if let Some(desc) = desc {
                    ui.text(desc).text_sm().muted();
                }
            });
            ui.row()
                .gap(8)
                .items_center()
                .children(|ui| control(ui, row, settings, updater, ev, retheme));
        });
}

fn control(
    ui: &mut Ui<'_>,
    row: Row,
    settings: &mut Settings,
    updater: &UpdateManager,
    ev: &mut SettingsEvents,
    retheme: &mut bool,
) {
    let switch = |ui: &mut Ui<'_>, value: &mut bool| ui.switch(value, "").changed();
    match row {
        Row::Language => ev.changed |= language_select(ui, settings),
        Row::SmartDetect => ev.changed |= switch(ui, &mut settings.smart_detect),
        Row::DetectStartup => ev.changed |= switch(ui, &mut settings.detect_on_startup),
        Row::ShowRecent => ev.changed |= switch(ui, &mut settings.show_recent),
        Row::AlwaysOnTop => {
            if switch(ui, &mut settings.always_on_top) {
                ui.set_always_on_top(settings.always_on_top);
                ev.changed = true;
            }
        }
        Row::Mode => ev.changed |= appearance_tabs(ui, settings),
        Row::LightTheme => {
            if light_theme_tiles(ui, settings) {
                *retheme = true;
                ev.changed = true;
            }
        }
        Row::DarkTheme => {
            if dark_theme_tiles(ui, settings) {
                *retheme = true;
                ev.changed = true;
            }
        }
        Row::FontSize => {
            let size = settings.font_size.round();
            let mut next = None;
            if ui
                .button(t!("settings-font-smaller"))
                .small()
                .icon(IconName::Minus)
                .icon_only()
                .tooltip(t!("settings-font-smaller"))
                .disabled(size <= 12.0)
                .clicked()
            {
                next = Some(size - 1.0);
            }
            ui.text(format_args!("{size:.0}"))
                .w(28)
                .text_align(cpui::Align::Center);
            if ui
                .button(t!("settings-font-larger"))
                .small()
                .icon(IconName::Plus)
                .icon_only()
                .tooltip(t!("settings-font-larger"))
                .disabled(size >= 18.0)
                .clicked()
            {
                next = Some(size + 1.0);
            }
            if let Some(size) = next {
                settings.font_size = size;
                *retheme = true;
                ev.changed = true;
            }
        }
        Row::Compact => {
            if switch(ui, &mut settings.compact) {
                *retheme = true;
                ev.changed = true;
            }
        }
        Row::SyntaxHighlight => ev.changed |= switch(ui, &mut settings.syntax_highlight),
        Row::WindowFrame => {
            let modes = [
                (false, t!("settings-window-frameless")),
                (true, t!("settings-window-system")),
            ];
            if ui.tabs(&mut settings.use_system_titlebar, &modes).changed() {
                ev.chrome_changed = true;
                ev.changed = true;
            }
        }
        Row::ClearRecent => {
            if ui
                .button(t!("common-clear"))
                .small()
                .disabled(settings.recent.is_empty())
                .clicked()
            {
                settings.recent.clear();
                ui.toast(t!("settings-clear-recent-done")).success();
                ev.changed = true;
            }
        }
        Row::ClearFavorites => {
            if ui
                .button(t!("common-clear"))
                .small()
                .disabled(settings.favorites.is_empty())
                .clicked()
            {
                ui.open_dialog(("settings", "clear-favorites"));
            }
        }
        Row::ConfigFolder => {
            if ui
                .button(t!("settings-open-folder"))
                .small()
                .icon(IconName::FolderOpen)
                .clicked()
                && let Some(dir) = Settings::config_dir()
            {
                let _ = std::fs::create_dir_all(&dir);
                let _ = open::that(dir);
            }
        }
        Row::UpdateCheck => update_controls(ui, updater, ev),
        Row::UpdateStartup => ev.changed |= switch(ui, &mut settings.check_updates_on_startup),
        Row::ReplayWelcome => {
            if ui
                .button(t!("settings-replay-welcome-btn"))
                .small()
                .clicked()
            {
                ev.replay_welcome = true;
            }
        }
        Row::Links => {
            let links = [
                (t!("settings-link-github"), GITHUB_REPO_URL),
                (t!("settings-link-releases"), GITHUB_RELEASES_URL),
                (t!("settings-link-cpui"), "https://cpui.io"),
            ];
            for (label, url) in links {
                if ui
                    .button(label)
                    .link()
                    .small()
                    .icon_end(IconName::ExternalLink)
                    .clicked()
                {
                    let _ = open::that(url);
                }
            }
        }
    }
}

fn update_status(updater: &UpdateManager) -> String {
    let version = env!("CARGO_PKG_VERSION");
    match updater.state() {
        UpdateState::Idle => t!("settings-update-desc-idle", version = version).to_string(),
        UpdateState::Checking { .. } => t!("settings-update-desc-checking").to_string(),
        UpdateState::UpToDate { latest } => t!(
            "settings-update-desc-uptodate",
            version = latest.to_string()
        )
        .to_string(),
        UpdateState::Available { release, .. } => t!(
            "settings-update-desc-available",
            version = release.tag_name.as_str()
        )
        .to_string(),
        UpdateState::Downloading {
            release, progress, ..
        } => match progress.phase {
            DownloadPhase::Downloading => t!(
                "settings-update-desc-downloading",
                version = release.tag_name.as_str()
            )
            .to_string(),
            DownloadPhase::Verifying => t!(
                "settings-update-desc-verifying",
                version = release.tag_name.as_str()
            )
            .to_string(),
        },
        UpdateState::Ready { release, .. } => t!(
            "settings-update-desc-ready",
            version = release.tag_name.as_str()
        )
        .to_string(),
        UpdateState::Error { error, .. } => update_dialog::format_update_error(error),
    }
}

fn update_controls(ui: &mut Ui<'_>, updater: &UpdateManager, ev: &mut SettingsEvents) {
    let check_again = |ui: &mut Ui<'_>, ev: &mut SettingsEvents| {
        if ui
            .button(t!("settings-update-check"))
            .ghost()
            .small()
            .icon(IconName::Refresh)
            .icon_only()
            .tooltip(t!("settings-update-check"))
            .clicked()
        {
            ev.check_updates = true;
        }
    };
    match updater.state() {
        UpdateState::Available { .. } => {
            if ui
                .button(t!("settings-update-view"))
                .primary()
                .small()
                .clicked()
            {
                ev.open_update_dialog = true;
            }
            check_again(ui, ev);
        }
        UpdateState::Downloading { .. } => {
            if ui
                .button(t!("settings-update-progress"))
                .small()
                .loading(true)
                .clicked()
            {
                ev.open_update_dialog = true;
            }
        }
        UpdateState::Ready { .. } => {
            if ui
                .button(t!("settings-update-install"))
                .primary()
                .small()
                .clicked()
            {
                ev.apply_update = true;
            }
        }
        UpdateState::Error {
            release: Some(_), ..
        } => {
            if ui.button(t!("settings-update-view")).small().clicked() {
                ev.open_update_dialog = true;
            }
            check_again(ui, ev);
        }
        _ => {
            if ui
                .button(t!("settings-update-check"))
                .small()
                .loading(updater.is_checking())
                .clicked()
            {
                ev.check_updates = true;
            }
        }
    }
}

/// Product block at the top of the About page: icon, name and version.
fn product(ui: &mut Ui<'_>) {
    let t = ui.theme();
    let dim = theme::text_dim(&t);
    let bg = theme::group_bg(&t);
    ui.column()
        .w_fill()
        .pt(20)
        .pb(16)
        .gap(6)
        .items_center()
        .bg(bg)
        .rounded(RADIUS_PANEL)
        .children(|ui| {
            if let Some(bmp) = brand_icon() {
                ui.image(bmp).size(64, 64);
            }
            ui.text(t!("app-title")).text_size(t.font_size + 7.0);
            ui.text(t!(
                "settings-about-version",
                version = env!("CARGO_PKG_VERSION")
            ))
            .text_sm()
            .text_color(dim);
        });
}

/// The Shortcuts page: every global shortcut with its keys.
fn shortcuts(ui: &mut Ui<'_>) {
    w::group(ui, |ui| {
        for &(label, keys) in SHORTCUTS {
            ui.key(("shortcut", label), |ui| {
                w::page::enter_group_row(ui);
                ui.row()
                    .w_fill()
                    .h(40)
                    .px(14)
                    .gap(12)
                    .items_center()
                    .children(|ui| {
                        ui.text(i18n::msg(label)).w_fill().truncate();
                        ui.kbd(keys);
                    });
            });
        }
    });
}
