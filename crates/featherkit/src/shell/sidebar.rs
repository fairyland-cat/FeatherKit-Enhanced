//! Left navigation card: home, recent tools, favorites, and foldable tool categories.
//!
//! Drawn inside the sidebar island. Rows use CPUI's `sidebar_item`, whose selected fill is the
//! neutral `muted` token (Winc marks the current row with grey, never with the accent).

use cpui::{Align, CursorIcon, IconName, Response, Side, Style, Ui, t};

use crate::actions::Command;
use crate::app::{Page, TabKey};
use crate::i18n;
use crate::registry::{Category, ToolId, meta, tools_in};
use crate::settings::Settings;
use crate::shell::brand_icon;
use crate::theme::{self, RADIUS_ROW};
use crate::widgets::{SlimScrollSpec, search_trigger, slim_scroll};

/// Events emitted by the sidebar that require root application state updates.
#[derive(Debug, Default)]
pub struct SidebarEvents {
    /// User chose a tool from the Recent Tools dropdown menu.
    pub open_recent: Option<ToolId>,
    /// User chose "Open in new tab" from a sidebar item's context menu.
    pub open_new_instance: Option<ToolId>,
    /// User clicked "Clear Recent" inside the Recent Tools dropdown menu.
    pub clear_recent: bool,
    /// User folded or unfolded a category group.
    pub toggle_category: Option<Category>,
    /// User clicked the Quick Search entry.
    pub open_search: bool,
}

/// Draws the sidebar content; the caller provides the card around it.
///
/// `show_brand_header` is `true` when the OS title bar is used: the card then starts with the
/// brand, the hide button and the Quick Search entry that the custom title bar would show.
pub fn show(
    ui: &mut Ui<'_>,
    active: &mut Page,
    settings: &Settings,
    show_brand_header: bool,
) -> SidebarEvents {
    let mut ev = SidebarEvents::default();
    // Sidebar rows address the primary instance of each tool: opening an instance #2 must not
    // hide the tool's highlight, and clicking its row reuses the primary instance.
    let primary = match *active {
        Page::Tool(key) => Page::Tool(TabKey::primary(key.tool)),
        Page::Home => Page::Home,
    };
    let mut nav_page = primary;
    let page = &mut nav_page;

    let top_pad = if show_brand_header { 8 } else { 4 };
    let outer_gap = if show_brand_header { 8 } else { 0 };
    ui.column()
        .fill()
        .pt(top_pad)
        .pb(4)
        .gap(outer_gap)
        .children(|ui| {
            if show_brand_header {
                ui.column().w_fill().px(8).gap(8).children(|ui| {
                    brand_header(ui);
                    if search_trigger(ui, 28.0) {
                        ev.open_search = true;
                    }
                });
            }

            let spec = SlimScrollSpec {
                pad_x: 8.0,
                pad_top: if show_brand_header { 0.0 } else { 4.0 },
                pad_bottom: 4.0,
                gap: 1.0,
            };
            let recent_btn = slim_scroll(ui, "sidebar", spec, |ui| {
                ui.sidebar_item(page, Page::Home, t!("app-home"))
                    .icon(IconName::Home);

                // Layout-stable single-row Recent Tools dropdown trigger (never shifts categories)
                let trigger = settings
                    .show_recent
                    .then(|| recent_trigger(ui, settings.recent.len()));

                if !settings.favorites.is_empty() {
                    caption(ui, t!("app-favorites"), None);
                    for &id in &settings.favorites {
                        let m = meta(id);
                        ui.key(("fav", id), |ui| {
                            let resp = ui
                                .sidebar_item(page, Page::Tool(id.into()), i18n::msg(m.name_id))
                                .icon(m.icon)
                                .response();
                            sidebar_context_menu(ui, &resp, id, &mut ev);
                        });
                    }
                }

                for &cat in Category::ALL {
                    let collapsed = settings.is_category_collapsed(cat);
                    let holds_active = tools_in(cat).any(|m| *page == Page::Tool(m.id.into()));
                    let fold = Some((collapsed, collapsed && holds_active));
                    let clicked = ui.key(("cat-head", cat), |ui| {
                        caption(ui, i18n::msg(cat.label_id()), fold)
                    });
                    if clicked {
                        ev.toggle_category = Some(cat);
                    }
                    if collapsed {
                        continue;
                    }
                    for item in tools_in(cat) {
                        let shadowed = settings.is_favorite(item.id);
                        ui.key(("cat", item.id), |ui| {
                            nav_item(
                                ui,
                                page,
                                Page::Tool(item.id.into()),
                                shadowed,
                                |ui, current| {
                                    let resp = ui
                                        .sidebar_item(
                                            current,
                                            Page::Tool(item.id.into()),
                                            i18n::msg(item.name_id),
                                        )
                                        .icon(item.icon)
                                        .response();
                                    sidebar_context_menu(ui, &resp, item.id, &mut ev);
                                },
                            );
                        });
                    }
                }

                trigger
            });

            if let Some(trigger) = recent_btn {
                recent_dropdown(ui, &trigger, settings, &mut ev);
            }
        });

    if nav_page != primary {
        *active = nav_page;
    }
    ev
}

/// Right-click entry point for opening another independent instance of a tool.
fn sidebar_context_menu(ui: &mut Ui<'_>, trigger: &Response, tool: ToolId, ev: &mut SidebarEvents) {
    ui.context_menu(trigger).children(|ui| {
        if ui
            .menu_item(t!("app-tab-open-new"))
            .icon(IconName::Plus)
            .clicked()
        {
            ev.open_new_instance = Some(tool);
        }
    });
}

fn brand_header(ui: &mut Ui<'_>) {
    let accent = ui.theme().accent;
    ui.row()
        .w_fill()
        .pl(6)
        .gap(8)
        .items_center()
        .children(|ui| {
            if let Some(bmp) = brand_icon() {
                ui.image(bmp).size(18, 18);
            } else {
                ui.icon(IconName::Leaf).size(16).text_color(accent);
            }
            ui.text(t!("app-title")).font_semibold().w_fill().truncate();
            ui.button(t!("app-sidebar-collapse"))
                .ghost()
                .small()
                .icon(IconName::Sidebar)
                .icon_only()
                .tooltip(t!("app-sidebar-collapse"))
                .action(Command::ToggleSidebar);
        });
}

/// Group caption in faint small text. With `fold = Some((collapsed, marked))` it is a foldable
/// category header with a chevron (and a dot when a folded group holds the current tool);
/// returns `true` when clicked.
fn caption(ui: &mut Ui<'_>, title: impl std::fmt::Display, fold: Option<(bool, bool)>) -> bool {
    let t = ui.theme();
    let dim = theme::text_dim(&t);
    let hover = theme::hover_bg(&t);
    let foldable = fold.is_some();
    let mut resp = None;
    ui.column().w_fill().pt(8).children(|ui| {
        let (_, r) = ui
            .row()
            .w_fill()
            .h(24)
            .px(8)
            .gap(6)
            .items_center()
            .rounded(RADIUS_ROW)
            .when(foldable, |r| r.hover(|s| s.bg(hover)))
            .children_with_response(|ui| {
                ui.text(title)
                    .text_sm()
                    .text_color(dim)
                    .font_medium()
                    .w_fill()
                    .truncate();
                if let Some((collapsed, marked)) = fold {
                    if marked {
                        ui.row()
                            .size(6, 6)
                            .rounded_full()
                            .bg(t.accent)
                            .children(|_| {});
                    }
                    let chevron = if collapsed {
                        IconName::ChevronRight
                    } else {
                        IconName::ChevronDown
                    };
                    ui.icon(chevron).size(12).text_color(dim);
                }
            });
        resp = Some(r);
    });
    let resp = resp.expect("caption row");
    if foldable && resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    foldable && resp.clicked()
}

/// Declares a sidebar item through `draw`; when `shadowed` the item is drawn against a copy of
/// the current page so it never highlights (the same tool is already highlighted elsewhere).
fn nav_item(
    ui: &mut Ui<'_>,
    page: &mut Page,
    value: Page,
    shadowed: bool,
    draw: impl FnOnce(&mut Ui<'_>, &mut Page),
) {
    if !shadowed {
        draw(ui, page);
        return;
    }
    let mut shadow = if *page == value { Page::Home } else { *page };
    let before = shadow;
    draw(ui, &mut shadow);
    if shadow != before {
        *page = shadow;
    }
}

fn recent_trigger(ui: &mut Ui<'_>, count: usize) -> Response {
    let t = ui.theme();
    let hover_bg = t.muted.alpha(0.5);
    let dim = theme::text_dim(&t);
    let (_, resp) = ui
        .container(Style::item(&t, 0.0))
        .items_center()
        .hover(|s| s.bg(hover_bg))
        .active(|s| s.bg(t.muted))
        .children_with_response(|ui| {
            ui.icon(IconName::History)
                .size(t.font_size + 2.0)
                .text_color(t.muted_foreground);
            ui.text(t!("app-recent")).w_fill().truncate();
            if count > 0 {
                ui.text(format_args!("{count}")).text_sm().text_color(dim);
            }
            ui.icon(IconName::ChevronRight).size(12).text_color(dim);
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp
}

fn recent_dropdown(
    ui: &mut Ui<'_>,
    trigger: &Response,
    settings: &Settings,
    ev: &mut SidebarEvents,
) {
    ui.dropdown_menu(trigger)
        .side(Side::Right)
        .align(Align::Start)
        .children(|ui| {
            ui.menu_label(t!("app-recent"));
            if settings.recent.is_empty() {
                ui.menu_item(t!("app-recent-empty")).disabled(true);
            } else {
                for &id in &settings.recent {
                    let m = meta(id);
                    ui.key(("recent-menu", id), |ui| {
                        if ui
                            .menu_item(i18n::msg(m.name_id))
                            .icon(m.icon)
                            .description(i18n::msg(m.category.label_id()))
                            .clicked()
                        {
                            ev.open_recent = Some(id);
                        }
                    });
                }
                ui.menu_separator();
                if ui
                    .menu_item(t!("settings-clear-recent"))
                    .icon(IconName::Eraser)
                    .danger()
                    .clicked()
                {
                    ev.clear_recent = true;
                }
            }
        });
}
