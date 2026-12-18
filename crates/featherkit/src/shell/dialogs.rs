//! Modal dialogs: Quick Search command palette (Ctrl+K).

use cpui::{CursorIcon, IconName, Key, Ui, t};

use crate::i18n;
use crate::registry::{ToolId, meta, search, visible_tools};
use crate::settings::Settings;
use crate::theme::{self, RADIUS_ROW};
use crate::widgets::{ModalPlace, ModalSpec, modal};

/// Dialog key for the Quick Search palette.
pub const QUICK_SEARCH_DIALOG: (&str, &str) = ("app", "quick-search");

/// Result rows visible at once; the list scrolls beyond this without cutting a row in half.
const VISIBLE_ROWS: usize = 8;

/// Why a row is listed: shown on the right of each result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Recent,
    Favorite,
    Catalog,
}

/// Result order for an empty query: recent tools, then favorites, then the rest of the catalog.
fn empty_query_order(recent: &[ToolId], favorites: &[ToolId]) -> Vec<(ToolId, Origin)> {
    let mut out: Vec<(ToolId, Origin)> = Vec::with_capacity(visible_tools().count());
    let tagged = recent
        .iter()
        .map(|&id| (id, Origin::Recent))
        .chain(favorites.iter().map(|&id| (id, Origin::Favorite)))
        .chain(visible_tools().map(|m| (m.id, Origin::Catalog)));
    for (id, origin) in tagged {
        if !out.iter().any(|&(seen, _)| seen == id) {
            out.push((id, origin));
        }
    }
    out
}

/// A tool chosen in the Ctrl+K palette. `new_tab` is true for Ctrl+Enter / Ctrl+Click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuickSearchChoice {
    pub tool: ToolId,
    pub new_tab: bool,
}

/// State for the Ctrl+K quick search palette.
#[derive(Default)]
pub struct QuickSearchState {
    pub open: bool,
    pub query: String,
    pub selected: usize,
}

impl QuickSearchState {
    /// Opens the palette with an empty query.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
    }
}

/// Width of the palette (Winc's quick-open panel).
const PALETTE_W: f32 = 560.0;
/// Distance of the palette from the top of the window.
const PALETTE_TOP: f32 = 56.0;
/// Height of a result row.
const ROW_H: f32 = 36.0;

/// Renders the Ctrl+K Quick Search palette; returns the chosen tool and whether it should be
/// opened in a fresh tab (Ctrl+Enter or Ctrl+Click).
pub fn quick_search_dialog(
    ui: &mut Ui<'_>,
    state: &mut QuickSearchState,
    settings: &Settings,
) -> Option<QuickSearchChoice> {
    let mut chosen: Option<QuickSearchChoice> = None;
    let spec = ModalSpec {
        width: PALETTE_W,
        height: None,
        place: ModalPlace::Top(PALETTE_TOP),
        dim: 0.6,
    };
    let mut open = state.open;

    modal(ui, QUICK_SEARCH_DIALOG, &mut open, spec, |ui| {
        let t = ui.theme();
        let dim = theme::text_dim(&t);
        ui.column().w_fill().p(6).gap(4).children(|ui| {
            let input_resp = ui
                .text_input(&mut state.query)
                .icon(IconName::Search)
                .placeholder(t!("app-search"))
                .clearable()
                .autofocus()
                .w_fill()
                .response();

            if input_resp.changed() {
                state.selected = 0;
            }

            let results: Vec<(ToolId, Origin)> = if state.query.trim().is_empty() {
                let recent = if settings.show_recent {
                    settings.recent.as_slice()
                } else {
                    &[]
                };
                empty_query_order(recent, &settings.favorites)
            } else {
                search(&state.query)
                    .into_iter()
                    .map(|id| (id, Origin::Catalog))
                    .collect()
            };
            if !results.is_empty() {
                if ui.key_pressed(Key::Down) {
                    state.selected = (state.selected + 1) % results.len();
                } else if ui.key_pressed(Key::Up) {
                    state.selected = (state.selected + results.len() - 1) % results.len();
                }
                state.selected = state.selected.min(results.len() - 1);

                if input_resp.submitted() || ui.key_pressed(Key::Enter) {
                    chosen = Some(QuickSearchChoice {
                        tool: results[state.selected].0,
                        new_tab: ui.input().command,
                    });
                }
            }

            if results.is_empty() {
                ui.column().w_fill().py(20).center().children(|ui| {
                    ui.empty(t!("app-search-empty"))
                        .icon(IconName::Search)
                        .description(t!("app-search-empty-desc"));
                });
            } else {
                let active_bg = t.muted;
                let hover_bg = theme::hover_bg(&t);
                let h = results.len().min(VISIBLE_ROWS) as f32 * ROW_H;

                ui.list(results.len()).row_height(ROW_H).h(h).show(|ui, i| {
                    let (id, origin) = results[i];
                    let m = meta(id);
                    let selected = i == state.selected;
                    let bg = if selected {
                        active_bg
                    } else {
                        t.surface.alpha(0.0)
                    };
                    let (_, resp) = ui
                        .row()
                        .w_fill()
                        .h(ROW_H)
                        .px(10)
                        .gap(10)
                        .items_center()
                        .bg(bg)
                        .rounded(RADIUS_ROW)
                        .when(!selected, |r| r.hover(|s| s.bg(hover_bg)))
                        .children_with_response(|ui| {
                            ui.icon(m.icon).size(16).text_color(if selected {
                                t.foreground
                            } else {
                                t.muted_foreground
                            });
                            ui.text(i18n::msg(m.name_id))
                                .layout_priority(1.0)
                                .truncate();
                            ui.text(i18n::msg(m.desc_id))
                                .text_sm()
                                .text_color(dim)
                                .w_fill()
                                .truncate();
                            let tag = match origin {
                                Origin::Recent => t!("app-recent"),
                                Origin::Favorite => t!("app-favorites"),
                                Origin::Catalog => i18n::msg(m.category.label_id()),
                            };
                            ui.text(tag).text_sm().text_color(dim);
                        });
                    if resp.hovered() {
                        ui.set_cursor(CursorIcon::Pointer);
                    }
                    if resp.clicked() {
                        chosen = Some(QuickSearchChoice {
                            tool: id,
                            new_tab: ui.input().command,
                        });
                    }
                });
            }

            // Keyboard shortcut legend footer
            ui.row()
                .w_fill()
                .px(6)
                .pt(2)
                .pb(2)
                .gap(14)
                .items_center()
                .children(|ui| {
                    hint(ui, "↑↓", t!("app-search-hint-nav"));
                    hint(ui, "Enter", t!("app-search-hint-open"));
                    hint(ui, "Ctrl+↵", t!("app-search-hint-new-tab"));
                    hint(ui, "Esc", t!("app-search-hint-close"));
                });
        });
    });

    state.open = open && chosen.is_none();
    chosen
}

fn hint(ui: &mut Ui<'_>, keys: &str, label: impl std::fmt::Display) {
    let dim = theme::text_dim(&ui.theme());
    ui.row().gap(6).items_center().children(|ui| {
        ui.kbd(keys);
        ui.text(label).text_sm().text_color(dim);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_lists_recent_then_favorites_then_catalog_once() {
        let recent = [ToolId::Regex, ToolId::Jwt];
        let favorites = [ToolId::Jwt, ToolId::Color];
        let order = empty_query_order(&recent, &favorites);
        assert_eq!(order.len(), visible_tools().count());
        assert_eq!(
            &order[..3],
            &[
                (ToolId::Regex, Origin::Recent),
                (ToolId::Jwt, Origin::Recent),
                (ToolId::Color, Origin::Favorite),
            ]
        );
        assert!(order[3..].iter().all(|&(_, o)| o == Origin::Catalog));
    }

    #[test]
    fn empty_query_without_history_is_catalog_order() {
        let order = empty_query_order(&[], &[]);
        assert!(
            order
                .iter()
                .map(|&(id, _)| id)
                .eq(visible_tools().map(|m| m.id))
        );
    }
}
