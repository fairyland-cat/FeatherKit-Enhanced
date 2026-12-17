//! Native CPUI rendering primitives for the tab bar: Home pill, tool tab capsules, closing ghosts,
//! sliding dividers, overflow edge fades, `+` button, and `⌄` tab list menu.

use cpui::{Align, CursorIcon, IconName, Rect, Response, Side, Ui, t};

use crate::app::{Page, TabKey};
use crate::i18n;
use crate::registry::meta;
use crate::theme::{self, RADIUS_ROW};

use super::TabEvents;
use super::motion::{
    BUTTON_SIZE, CLOSE_HIT_PAD, CLOSE_SIZE, HOME_W, TAB_CLOSE_GAP, TAB_DIVIDER_H, TAB_FADE,
    TAB_GAP, TAB_H, TAB_ICON_GAP, TAB_ICON_SIZE, TAB_PAD_L, TAB_PAD_R, TAB_RADIUS, reveal,
};

/// Result of rendering one tool tab capsule.
pub(super) struct TabOutput {
    pub(super) clicked: bool,
    pub(super) pressed: bool,
    pub(super) secondary_clicked: bool,
    pub(super) closed: bool,
    pub(super) tab_hovered: bool,
    pub(super) close_hovered: bool,
    pub(super) rect: Rect,
}

/// Visual and interaction inputs for rendering one tool tab.
pub(super) struct TabView<'a> {
    pub(super) id: TabKey,
    pub(super) name: &'a str,
    pub(super) full_w: f32,
    pub(super) grow: f32,
    pub(super) left_x: f32,
    pub(super) elided: bool,
    pub(super) current: bool,
    pub(super) marked: bool,
    pub(super) being_dragged: bool,
    pub(super) any_dragging: bool,
    pub(super) tab_was_hovered: bool,
    pub(super) close_was_hovered: bool,
    pub(super) order: &'a [TabKey],
    pub(super) selection: &'a [TabKey],
    pub(super) can_reopen: bool,
}

/// A 1×14 vertical hairline centered inside the 4 px gap between Home and the first tool tab;
/// `hidden` preserves the 4 px gap without drawing a line.
pub(super) fn home_divider(ui: &mut Ui<'_>, hidden: bool) {
    let t = ui.theme();
    let color = if hidden {
        t.surface.alpha(0.0)
    } else {
        theme::tab_divider(&t)
    };
    ui.row()
        .w(TAB_GAP)
        .h(TAB_DIVIDER_H)
        .justify_center()
        .children(|ui| {
            ui.row().w(1).h_fill().bg(color).children(|_| {});
        });
}

/// A 1×14 vertical hairline positioned inside the viewport stack immediately left of a plain tab,
/// moving pixel-for-pixel with that tab during reorder and close slides (Winc `top_bar.rs`).
pub(super) fn floating_divider(ui: &mut Ui<'_>, right_tab_left: f32) {
    let color = theme::tab_divider(&ui.theme());
    let x = (right_tab_left - TAB_GAP * 0.5 - 0.5).round();
    ui.row()
        .w(1)
        .h(TAB_DIVIDER_H)
        .offset(x, 0)
        .bg(color)
        .children(|_| {});
}

/// The pinned Home tab: a borderless 28×26 capsule aligned with the tool tabs.
/// Returns `(pressed_now, clicked, hovered)`.
pub(super) fn home_tab(ui: &mut Ui<'_>, current: bool, any_dragging: bool) -> (bool, bool, bool) {
    let t = ui.theme();
    let label = t!("app-home").to_string();
    let hover = theme::hover_bg(&t);
    let fill = if current {
        theme::tab_fill(&t)
    } else {
        t.surface.alpha(0.0)
    };
    let icon_color = if current {
        theme::accent_line(&t)
    } else {
        t.muted_foreground
    };
    let (hit, _) = ui
        .stack()
        .size(HOME_W, TAB_H)
        .center()
        .rounded(TAB_RADIUS)
        .bg(fill)
        .when(!current && !any_dragging, |r| r.hover(|s| s.bg(hover)))
        .children_with_response(|ui| {
            ui.icon(IconName::Home)
                .size(TAB_ICON_SIZE)
                .text_color(icon_color);
            ui.row().fill().children_with_response(|_| {}).1
        });
    if !any_dragging {
        ui.tooltip(&hit, &label);
        if hit.hovered() {
            ui.set_cursor(CursorIcon::Pointer);
        }
    }
    let pressed_now = ui.input().pressed && hit.pressed();
    (pressed_now, hit.clicked(), hit.hovered())
}

/// Renders one tool tab capsule inside the viewport stack with exact Winc geometry, multi-select
/// half-fill, open-grow reveal clipping, enlarged 20×20 close hit box, and full context menu.
pub(super) fn tool_tab(ui: &mut Ui<'_>, v: TabView<'_>, ev: &mut TabEvents) -> TabOutput {
    let t = ui.theme();
    let m = meta(v.id.tool);
    let hover = theme::hover_bg(&t);
    let dim = theme::text_dim(&t);
    let accent = theme::accent_line(&t);
    let active_fill = theme::tab_fill(&t);

    let fill = if v.current || v.being_dragged {
        active_fill
    } else if v.marked {
        t.surface.mix(active_fill, 0.5)
    } else {
        t.surface.alpha(0.0)
    };
    let (icon_color, text_color) = if v.current || v.being_dragged {
        (accent, t.foreground)
    } else if v.marked {
        (t.muted_foreground, t.foreground)
    } else {
        (t.muted_foreground, t.muted_foreground)
    };

    let show_close = v.current || v.being_dragged || (v.tab_was_hovered && !v.any_dragging);
    let growing = v.grow < 1.0;
    let shown_w = if growing {
        (v.full_w * v.grow).round().max(1.0)
    } else {
        v.full_w
    };
    let content_opacity = if growing { reveal(v.grow) } else { 1.0 };
    let close_hit_size = CLOSE_SIZE + 2.0 * CLOSE_HIT_PAD;
    let close_hit_offset = -(TAB_PAD_R - CLOSE_HIT_PAD);

    let mut closed = false;
    let mut close_hovered = false;
    let (hit, outer) = ui
        .row()
        .w(shown_w)
        .h(TAB_H)
        .offset(v.left_x, 0)
        .overflow_hidden()
        .when(growing, |r| r.opacity(content_opacity))
        .children(|ui| {
            ui.stack()
                .w(v.full_w)
                .h(TAB_H)
                .rounded(TAB_RADIUS)
                .bg(fill)
                .when(
                    !v.current && !v.being_dragged && !v.marked && !v.any_dragging,
                    |r| r.hover(|s| s.bg(hover)),
                )
                .children_with_response(|ui| {
                    ui.row()
                        .w_fill()
                        .h_fill()
                        .pl(TAB_PAD_L)
                        .pr(TAB_PAD_R)
                        .items_center()
                        .children(|ui| {
                            ui.icon(m.icon).size(TAB_ICON_SIZE).text_color(icon_color);
                            ui.row().w(TAB_ICON_GAP).children(|_| {});
                            ui.text(v.name).text_color(text_color).w_fill().truncate();
                            // Always reserve close-button room so labels never shift on hover.
                            ui.row()
                                .w(TAB_CLOSE_GAP + CLOSE_SIZE)
                                .h(CLOSE_SIZE)
                                .children(|_| {});
                        });

                    // Whole-tab hit layer above the icon/label (non-close area).
                    let (_, hit) = ui.row().fill().children_with_response(|_| {});
                    ui.grab(&hit);

                    if show_close {
                        let close_hot = v.close_was_hovered && !v.any_dragging;
                        let close_color = if close_hot { t.muted_foreground } else { dim };
                        let (close_hit, _) = ui
                            .stack()
                            .size(close_hit_size, close_hit_size)
                            .center()
                            .self_center()
                            .justify_self_end()
                            .offset(close_hit_offset, 0)
                            .children_with_response(|ui| {
                                ui.stack()
                                    .size(CLOSE_SIZE, CLOSE_SIZE)
                                    .center()
                                    .rounded_full()
                                    .when(close_hot, |r| r.bg(hover))
                                    .children(|ui| {
                                        ui.icon(IconName::Close).size(10).text_color(close_color);
                                    });
                                ui.row().fill().children_with_response(|_| {}).1
                            });
                        closed = close_hit.clicked();
                        close_hovered = close_hit.hovered();
                    }

                    hit
                })
        });

    if v.elided && !v.any_dragging {
        ui.tooltip(&hit, v.name);
    }
    if outer.hovered() && !v.any_dragging {
        ui.set_cursor(CursorIcon::Pointer);
    }

    // Context menu operates on the active multi-selection when right-clicking a selected tab,
    // or strictly on the right-clicked tab otherwise (exact Winc tab_menu semantics).
    let target_selection: Vec<TabKey> = if v.selection.len() > 1 && v.selection.contains(&v.id) {
        v.selection.to_vec()
    } else {
        vec![v.id]
    };
    let indices: Vec<usize> = target_selection
        .iter()
        .filter_map(|t_id| v.order.iter().position(|id| id == t_id))
        .collect();
    let first_idx = indices.iter().copied().min().unwrap_or(0);
    let last_idx = indices.iter().copied().max().unwrap_or(0);
    let has_left = first_idx > 0;
    let has_right = last_idx + 1 < v.order.len();
    let has_others = target_selection.len() < v.order.len();

    ui.context_menu(&hit).children(|ui| {
        if ui
            .menu_item(t!("app-tab-open-new"))
            .icon(IconName::Plus)
            .clicked()
        {
            ev.open_new_instance = Some(v.id);
        }
        ui.menu_separator();
        if ui.menu_item(t!("app-tab-close")).clicked() {
            ev.close_tabs = target_selection.clone();
        }
        if ui
            .menu_item(t!("app-tab-close-others"))
            .disabled(!has_others)
            .clicked()
        {
            ev.keep_only = Some(target_selection.clone());
        }
        if ui
            .menu_item(t!("app-tab-close-left"))
            .disabled(!has_left)
            .clicked()
        {
            ev.close_left = v.order.get(first_idx).copied();
        }
        if ui
            .menu_item(t!("app-tab-close-right"))
            .disabled(!has_right)
            .clicked()
        {
            ev.close_right = v.order.get(last_idx).copied();
        }
        if ui.menu_item(t!("app-tab-close-all")).clicked() {
            ev.close_all = true;
        }
        ui.menu_separator();
        if ui
            .menu_item(t!("app-tab-reopen"))
            .disabled(!v.can_reopen)
            .clicked()
        {
            ev.reopen_closed = true;
        }
    });

    TabOutput {
        clicked: hit.clicked(),
        pressed: hit.pressed(),
        secondary_clicked: hit.secondary_clicked(),
        closed,
        tab_hovered: outer.hovered(),
        close_hovered,
        rect: outer.rect(),
    }
}

/// Renders a non-interactive fading ghost of a recently closed tab (Winc `TabGhost`).
pub(super) fn ghost_tab(
    ui: &mut Ui<'_>,
    id: TabKey,
    left_x: f32,
    width: f32,
    active: bool,
    opacity: f32,
) {
    if opacity <= 0.005 || width <= 0.0 {
        return;
    }
    let t = ui.theme();
    let m = meta(id.tool);
    let name = i18n::msg(m.name_id).to_string();
    let fill = if active {
        theme::tab_fill(&t)
    } else {
        t.surface.alpha(0.0)
    };
    let (icon_color, text_color) = if active {
        (theme::accent_line(&t), t.foreground)
    } else {
        (t.muted_foreground, t.muted_foreground)
    };

    ui.row()
        .w(width)
        .h(TAB_H)
        .offset(left_x, 0)
        .pl(TAB_PAD_L)
        .pr(TAB_PAD_R)
        .items_center()
        .rounded(TAB_RADIUS)
        .bg(fill)
        .opacity(opacity)
        .overflow_hidden()
        .children(|ui| {
            ui.icon(m.icon).size(TAB_ICON_SIZE).text_color(icon_color);
            ui.row().w(TAB_ICON_GAP).children(|_| {});
            ui.text(&name).text_color(text_color).w_fill().truncate();
            ui.row()
                .w(TAB_CLOSE_GAP + CLOSE_SIZE)
                .h(CLOSE_SIZE)
                .children(|_| {});
        });
}

/// Non-interactive 24 px quadratic fade gradients on clipped left/right overflow edges, built
/// strictly from native CPUI containers (exact Winc `view::fade` curve `a * a`).
pub(super) fn edge_fades(ui: &mut Ui<'_>, view_w: f32, scroll: f32, max_scroll: f32) {
    if view_w <= TAB_FADE || max_scroll <= 0.5 {
        return;
    }
    let surface = ui.theme().surface;
    let steps = TAB_FADE as usize;

    let left_strength = (scroll / TAB_FADE).clamp(0.0, 1.0);
    if left_strength > 0.005 {
        ui.row().w(TAB_FADE).h(TAB_H).offset(0, 0).children(|ui| {
            for i in 0..steps {
                let t = (i as f32 + 0.5) / steps as f32;
                let a = 1.0 - t;
                ui.row()
                    .w(1)
                    .h_fill()
                    .bg(surface.alpha(left_strength * a * a))
                    .children(|_| {});
            }
        });
    }

    let right_strength = ((max_scroll - scroll) / TAB_FADE).clamp(0.0, 1.0);
    if right_strength > 0.005 {
        let x = (view_w - TAB_FADE).max(0.0);
        ui.row().w(TAB_FADE).h(TAB_H).offset(x, 0).children(|ui| {
            for i in 0..steps {
                let t = (i as f32 + 0.5) / steps as f32;
                let a = t;
                ui.row()
                    .w(1)
                    .h_fill()
                    .bg(surface.alpha(right_strength * a * a))
                    .children(|_| {});
            }
        });
    }
}

/// `+` button following the last tab (or pinned right of the strip on overflow), styled like
/// Winc's top-bar `new_tab` button.
pub(super) fn new_tab_button(ui: &mut Ui<'_>, was_hovered: bool, any_dragging: bool) -> Response {
    let label = t!("app-tab-new").to_string();
    top_bar_icon_button(
        ui,
        IconName::Plus,
        13.0,
        &label,
        was_hovered,
        false,
        any_dragging,
    )
}

/// `⌄` menu listing every open tab, plus reopen / close-others / close-all.
/// Returns `(hovered, menu_open)`.
#[allow(clippy::too_many_arguments)]
pub(super) fn overflow_menu(
    ui: &mut Ui<'_>,
    page: Page,
    tabs: &[TabKey],
    was_hovered: bool,
    was_open: bool,
    can_reopen: bool,
    any_dragging: bool,
    ev: &mut TabEvents,
) -> (bool, bool) {
    let label = t!("app-tab-list").to_string();
    let trigger = top_bar_icon_button(
        ui,
        IconName::ChevronDown,
        13.0,
        &label,
        was_hovered,
        was_open,
        any_dragging,
    );
    let hovered = trigger.hovered();
    let open = ui
        .dropdown_menu(&trigger)
        .side(Side::Bottom)
        .align(Align::End)
        .children(|ui| {
            for &id in tabs {
                let m = meta(id.tool);
                ui.key(("tab-menu", id), |ui| {
                    let item = ui
                        .menu_item(i18n::msg(m.name_id))
                        .icon(m.icon)
                        .when(page == Page::Tool(id), |i| i.icon(IconName::Check));
                    if item.clicked() {
                        ev.activate = Some(Page::Tool(id));
                    }
                });
            }
            ui.menu_separator();
            if ui
                .menu_item(t!("app-tab-reopen"))
                .disabled(!can_reopen)
                .clicked()
            {
                ev.reopen_closed = true;
            }
            let active_tool = match page {
                Page::Tool(id) => Some(id),
                Page::Home => None,
            };
            if ui
                .menu_item(t!("app-tab-close-others"))
                .disabled(tabs.len() < 2 || active_tool.is_none())
                .clicked()
            {
                ev.keep_only = active_tool.map(|id| vec![id]);
            }
            if ui.menu_item(t!("app-tab-close-all")).clicked() {
                ev.close_all = true;
            }
        })
        .is_some();
    (hovered, open)
}

/// A 28×28 borderless icon button matching Winc's `draw_button`: transparent at rest with a muted
/// glyph, soft hover fill on hover, and pressed neutral fill (`t.muted`) + foreground glyph while
/// its menu is open.
fn top_bar_icon_button(
    ui: &mut Ui<'_>,
    icon: IconName,
    icon_size: f32,
    label: &str,
    was_hovered: bool,
    active: bool,
    any_dragging: bool,
) -> Response {
    let t = ui.theme();
    let hover = theme::hover_bg(&t);
    let fill = if active {
        t.muted
    } else {
        t.surface.alpha(0.0)
    };
    let color = if active || (was_hovered && !any_dragging) {
        t.foreground
    } else {
        t.muted_foreground
    };
    let (hit, _) = ui
        .stack()
        .size(BUTTON_SIZE, BUTTON_SIZE)
        .center()
        .rounded(RADIUS_ROW)
        .bg(fill)
        .when(!any_dragging, |r| r.hover(|s| s.bg(hover)))
        .children_with_response(|ui| {
            ui.icon(icon).size(icon_size).text_color(color);
            ui.row().fill().children_with_response(|_| {}).1
        });
    if !any_dragging {
        ui.tooltip(&hit, label);
        if hit.hovered() {
            ui.set_cursor(CursorIcon::Pointer);
        }
    }
    hit
}
