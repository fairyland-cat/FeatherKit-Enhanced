//! Start page: product name, clipboard finding, start actions, recent tools and favorites.

use std::fmt::Display;

use cpui::{Color, CursorIcon, IconName, Ui, t};

use crate::i18n;
use crate::registry::{ToolId, meta, visible_tools};
use crate::settings::Settings;
use crate::theme::{self, RADIUS_PANEL, RADIUS_ROW};

/// Maximum characters kept for the one-line clipboard preview.
const PREVIEW_CHARS: usize = 160;

/// Clipboard smart detection state rendered on the Home page.
#[derive(Debug, Default, Clone)]
pub struct DetectState {
    /// Clipboard text that produced `suggestions`.
    pub payload: String,
    /// One-line, whitespace-collapsed excerpt of `payload` for display.
    pub preview: String,
    /// Character count of the trimmed payload.
    pub chars: usize,
    /// Ordered candidate tools (at most 3 displayed).
    pub suggestions: Vec<ToolId>,
    /// Whether the user dismissed the banner for the current payload.
    pub dismissed: bool,
}

impl DetectState {
    /// Builds the state for a detected `payload` and its candidate tools.
    pub fn new(payload: &str, suggestions: Vec<ToolId>) -> Self {
        let trimmed = payload.trim();
        let mut preview = String::new();
        let mut len = 0;
        let mut truncated = false;
        for word in trimmed.split_whitespace() {
            let word_len = word.chars().count();
            if len + word_len > PREVIEW_CHARS {
                truncated = true;
                break;
            }
            if len > 0 {
                preview.push(' ');
                len += 1;
            }
            preview.push_str(word);
            len += word_len;
        }
        if preview.is_empty() && !trimmed.is_empty() {
            preview = trimmed.chars().take(PREVIEW_CHARS).collect();
        }
        if truncated {
            preview.push('…');
        }
        Self {
            payload: payload.to_owned(),
            preview,
            chars: trimmed.chars().count(),
            suggestions,
            dismissed: false,
        }
    }
}
/// Interaction events produced by the Home page.
#[derive(Debug, Default)]
pub struct HomeEvents {
    pub open_tool: Option<ToolId>,
    pub open_with_payload: Option<(ToolId, String)>,
    pub check_clipboard: bool,
    pub dismiss_detect: bool,
    pub open_search: bool,
    pub open_settings: bool,
    pub open_file: bool,
    pub clear_recent: bool,
}

/// Width of the start page column.
const COLUMN_W: f32 = 480.0;
/// Height of a start page row.
const ROW_H: f32 = 32.0;
/// Tools suggested before anything has been used or favorited.
const SUGGESTED: [ToolId; 5] = [
    ToolId::JsonFormatter,
    ToolId::Base64Text,
    ToolId::Timestamp,
    ToolId::Uuid,
    ToolId::Hash,
];

/// Draws the start page: a centered column with the product name, the clipboard finding,
/// start actions, recent tools and favorites (Winc's start page).
pub fn show(ui: &mut Ui<'_>, settings: &Settings, detect: &DetectState) -> HomeEvents {
    let mut ev = HomeEvents::default();
    let (_, win_h) = ui.window_size();
    let top = (win_h * 0.08).clamp(20.0, 72.0);

    ui.scroll().fill().children(|ui| {
        ui.column()
            .w_fill()
            .items_center()
            .px(24)
            .pt(top)
            .pb(32)
            .children(|ui| {
                ui.column().w_fill().max_w(COLUMN_W).gap(20).children(|ui| {
                    title_block(ui);

                    if settings.smart_detect && !detect.dismissed && !detect.suggestions.is_empty()
                    {
                        detect_block(ui, detect, &mut ev);
                    }

                    start_block(ui, settings, &mut ev);

                    let recent = settings.show_recent && !settings.recent.is_empty();
                    if recent {
                        tool_block(ui, t!("app-recent"), &settings.recent, true, &mut ev);
                    }
                    if !settings.favorites.is_empty() {
                        let favorites = &settings.favorites;
                        tool_block(ui, t!("app-favorites"), favorites, false, &mut ev);
                    }
                    if !recent && settings.favorites.is_empty() {
                        tool_block(ui, t!("app-suggested"), &SUGGESTED, false, &mut ev);
                    }
                });
            });
    });

    ev
}

/// Product name and version.
fn title_block(ui: &mut Ui<'_>) {
    let t = ui.theme();
    let dim = theme::text_dim(&t);
    ui.column().w_fill().px(10).gap(2).children(|ui| {
        ui.text(t!("app-title")).text_size(t.font_size + 13.0);
        ui.text(t!(
            "app-start-version",
            version = env!("CARGO_PKG_VERSION"),
            count = visible_tools().count()
        ))
        .text_sm()
        .text_color(dim);
    });
}

/// Section caption with an optional text action on the right; returns `true` when the action
/// is clicked.
fn section_title(ui: &mut Ui<'_>, title: impl Display, action: Option<&str>) -> bool {
    let dim = theme::text_dim(&ui.theme());
    let mut clicked = false;
    ui.row()
        .w_fill()
        .h(28)
        .pl(10)
        .pr(4)
        .items_center()
        .children(|ui| {
            ui.text(title)
                .text_sm()
                .font_medium()
                .text_color(dim)
                .w_fill();
            if let Some(label) = action {
                clicked = text_action(ui, label);
            }
        });
    clicked
}

/// A quiet text button (Winc's "Clear" beside a section title); returns `true` when clicked.
fn text_action(ui: &mut Ui<'_>, label: &str) -> bool {
    let t = ui.theme();
    let hover = theme::hover_bg(&t);
    let (_, resp) = ui
        .row()
        .h(24)
        .px(8)
        .items_center()
        .rounded(RADIUS_ROW)
        .hover(|s| s.bg(hover))
        .children_with_response(|ui| {
            ui.text(label).text_sm().muted();
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp.clicked()
}

/// One clickable row: icon, label, then `trailing` on the right. Returns `true` when clicked.
fn row(
    ui: &mut Ui<'_>,
    icon: IconName,
    icon_color: Color,
    label: impl Display,
    trailing: impl FnOnce(&mut Ui<'_>),
) -> bool {
    let t = ui.theme();
    let hover = theme::hover_bg(&t);
    let (_, resp) = ui
        .row()
        .w_fill()
        .h(ROW_H)
        .pl(10)
        .pr(8)
        .gap(12)
        .items_center()
        .rounded(RADIUS_ROW)
        .hover(|s| s.bg(hover))
        .active(|s| s.bg(t.muted))
        .children_with_response(|ui| {
            ui.icon(icon).size(16).text_color(icon_color);
            ui.text(label).w_fill().truncate();
            trailing(ui);
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp.clicked()
}

/// "Start": the app's entry points, each with its shortcut.
fn start_block(ui: &mut Ui<'_>, settings: &Settings, ev: &mut HomeEvents) {
    let accent = ui.theme().muted_foreground;
    ui.column().w_fill().children(|ui| {
        section_title(ui, t!("app-start-section"), None);
        let search = t!("app-start-search");
        if row(ui, IconName::Search, accent, search, |ui| {
            ui.kbd("Ctrl K");
        }) {
            ev.open_search = true;
        }
        if settings.smart_detect {
            let label = t!("app-detect-clipboard");
            if row(ui, IconName::ClipboardCheck, accent, label, |ui| {
                ui.kbd("Ctrl Shift V");
            }) {
                ev.check_clipboard = true;
            }
        }
        let open = t!("app-start-open-file");
        if row(ui, IconName::FileOpen, accent, open, |_| {}) {
            ev.open_file = true;
        }
        if row(ui, IconName::Settings, accent, t!("app-settings"), |ui| {
            ui.kbd("Ctrl ,");
        }) {
            ev.open_settings = true;
        }
    });
}

/// A list of tools; recent lists get a "Clear" action.
fn tool_block(
    ui: &mut Ui<'_>,
    title: impl Display,
    tools: &[ToolId],
    clearable: bool,
    ev: &mut HomeEvents,
) {
    let t = ui.theme();
    let dim = theme::text_dim(&t);
    let clear = t!("app-start-clear").to_string();
    ui.column().w_fill().children(|ui| {
        if section_title(ui, title, clearable.then_some(clear.as_str())) {
            ev.clear_recent = true;
        }
        for &id in tools {
            let m = meta(id);
            ui.key(("home-tool", id), |ui| {
                let category = i18n::msg(m.category.label_id());
                let name = i18n::msg(m.name_id);
                if row(ui, m.icon, t.muted_foreground, name, |ui| {
                    ui.text(category).text_sm().text_color(dim);
                }) {
                    ev.open_tool = Some(id);
                }
            });
        }
    });
}

/// What was found on the clipboard and the tools that can open it.
fn detect_block(ui: &mut Ui<'_>, detect: &DetectState, ev: &mut HomeEvents) {
    let t = ui.theme();
    let bg = theme::group_bg(&t);
    ui.column().w_fill().children(|ui| {
        section_title(ui, t!("app-detect-source", count = detect.chars), None);
        ui.column()
            .w_fill()
            .pl(12)
            .pr(8)
            .py(10)
            .gap(10)
            .bg(bg)
            .rounded(RADIUS_PANEL)
            .children(|ui| {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.icon(IconName::Clipboard)
                        .size(15)
                        .text_color(t.muted_foreground);
                    ui.text(&detect.preview)
                        .mono()
                        .text_sm()
                        .w_fill()
                        .truncate();
                    if ui
                        .button(t!("app-detect-dismiss"))
                        .ghost()
                        .small()
                        .icon(IconName::Close)
                        .icon_only()
                        .tooltip(t!("app-detect-dismiss"))
                        .clicked()
                    {
                        ev.dismiss_detect = true;
                    }
                });
                ui.flow().w_fill().gap(6).items_center().children(|ui| {
                    for (idx, &id) in detect.suggestions.iter().take(3).enumerate() {
                        let m = meta(id);
                        let name = i18n::msg(m.name_id).to_string();
                        let clicked = if idx == 0 {
                            ui.button(t!("app-detect-open", tool = name))
                                .primary()
                                .small()
                                .icon(m.icon)
                                .clicked()
                        } else {
                            ui.button(name).small().icon(m.icon).clicked()
                        };
                        if clicked {
                            ev.open_with_payload = Some((id, detect.payload.clone()));
                        }
                    }
                });
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_collapses_whitespace_and_counts_chars() {
        let s = DetectState::new(
            "  {\n  \"a\": 1,\n  \"b\": 2\n}\n",
            vec![ToolId::JsonFormatter],
        );
        assert_eq!(s.preview, "{ \"a\": 1, \"b\": 2 }");
        assert_eq!(s.chars, "{\n  \"a\": 1,\n  \"b\": 2\n}".chars().count());
        assert!(!s.dismissed);
    }

    #[test]
    fn preview_truncates_long_payloads() {
        let long = "word ".repeat(200);
        let s = DetectState::new(&long, Vec::new());
        assert!(s.preview.ends_with('…'));
        assert!(s.preview.chars().count() <= PREVIEW_CHARS + 1);

        let blob = "x".repeat(500);
        let s = DetectState::new(&blob, Vec::new());
        assert_eq!(s.preview.chars().count(), PREVIEW_CHARS + 1);
        assert_eq!(s.chars, 500);
    }
}
