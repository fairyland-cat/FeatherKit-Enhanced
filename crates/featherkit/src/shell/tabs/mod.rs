//! Tab bar at the top of the content card: Home, open tool tabs, `+`, and `⌄` (aligned visually
//! and functionally with Winc's `view/workspace/top_bar.rs` and `app/workspace/tab_drag.rs`).
//!
//! Built strictly from native CPUI containers and widgets:
//! - Borderless 26 px capsules (`radius = 8`), text-fitted widths measured via `Ui::font_system`,
//!   active `tab_fill`, hover `hover_bg`, multi-selected half-fill (`Ctrl`/`Shift` click), and
//!   sliding 1×14 hairlines between adjacent plain tabs.
//! - Silky cursor-following drag reorder: lifted to top Z-order, live edge-vs-center swap loop,
//!   150 ms cubic ease-out neighbor & drop-settle slides, edge auto-scroll when overflowing, and
//!   hover suppression during drag.
//! - Smooth open grow-in (`150 ms` + `reveal`), close ghost fade-out (`70 ms`) + collapse slide
//!   (`150 ms`), rapid-close `width_lock` under the pointer, 24 px quadratic overflow edge fades,
//!   and smooth wheel scroll glide.

mod drag;
mod item;
mod motion;

use cpui::{Font, Rect, Ui};

use crate::app::{Page, TabKey};
use crate::i18n;
use crate::registry::meta;

use self::drag::{DRAG_THRESHOLD, TabBarState, TabDrag, tab_slot};
use self::item::{
    TabView, edge_fades, floating_divider, ghost_tab, home_divider, home_tab, new_tab_button,
    overflow_menu, tool_tab,
};
use self::motion::{
    BUTTON_SIZE, OVERFLOW_BTN_GAP, TAB_FADE, TAB_GAP, TAB_INSET, TAB_LIST_GAP, TAB_RIGHT_INSET,
    measure_tab_width, snap_scroll, tab_width_limit,
};

pub use self::motion::TAB_BAR_H;

/// Interactions reported by the tab bar.
#[derive(Debug, Default, Clone)]
pub struct TabEvents {
    /// A tab (or Home) was activated.
    pub activate: Option<Page>,
    /// One or more tabs were closed (close button, middle click, or context menu "Close tab").
    pub close_tabs: Vec<TabKey>,
    /// "Close tabs to the left" was chosen anchored on the given tab.
    pub close_left: Option<TabKey>,
    /// "Close tabs to the right" was chosen anchored on the given tab.
    pub close_right: Option<TabKey>,
    /// "Close other tabs" was chosen, keeping only the listed tabs open.
    pub keep_only: Option<Vec<TabKey>>,
    /// "Close all tabs" was chosen.
    pub close_all: bool,
    /// "Reopen closed tab" was chosen from a tab menu.
    pub reopen_closed: bool,
    /// Tab order changed via drag-to-reorder (or group gather).
    pub new_order: Option<Vec<TabKey>>,
    /// The `+` button was clicked to open a tool via Quick Search.
    pub open_search: bool,
    /// "Open in new tab" was chosen from a tab context menu.
    pub open_new_instance: Option<TabKey>,
}

/// Draws the tab bar for `tabs` with `page` current.
///
/// `leading` is drawn before the Home tab (used to place the sidebar expand toggle when the OS
/// title bar is active and the sidebar is hidden).
pub fn show(
    ui: &mut Ui<'_>,
    page: Page,
    tabs: &[TabKey],
    can_reopen: bool,
    leading: impl FnOnce(&mut Ui<'_>),
) -> TabEvents {
    let mut ev = TabEvents::default();
    let state_key = ("shell", "tab-bar");
    let mut state = ui.local(state_key, TabBarState::default);

    let now = ui.elapsed();
    let dt = now
        .saturating_sub(state.last_time)
        .as_secs_f32()
        .clamp(0.0, 1.0 / 15.0);
    state.last_time = now;
    let animate = ui.theme().motion > 0.0;
    state.settle(now);

    let pointer = ui.pointer();
    let pointer_down = ui.input().down && !ui.input().cancel;
    let pressed_this_pass = ui.input().pressed;
    let cmd_held = ui.input().command;
    let shift_held = ui.input().shift;
    let wheel = if ui.input().scroll_x != 0.0 {
        ui.input().scroll_x
    } else {
        ui.input().scroll
    };

    // Detect single-tab open/close relative to the previous pass before measuring widths.
    state.detect_tab_changes(tabs, now, animate);

    // Clear stale drag if the grabbed tab was closed externally.
    if let Some(drag) = state.drag
        && !tabs.contains(&drag.tool)
    {
        state.drag = None;
    }

    let mut order = tabs.to_vec();
    let mut order_changed = false;
    let mut effective_page = page;
    let mut suppress_activate = false;

    // Pre-check whether drag is currently active so Home tab suppresses hover during drag.
    let mut any_dragging = pointer_down && state.is_dragging();
    let mut drag_just_started = None;
    if pointer_down
        && let Some(drag) = &mut state.drag
        && let Some((px, py)) = pointer
    {
        drag.last_x = px;
        if !drag.moving
            && ((px - drag.start.0).abs() >= DRAG_THRESHOLD
                || (py - drag.start.1).abs() >= DRAG_THRESHOLD)
        {
            drag.moving = true;
            any_dragging = true;
            drag_just_started = Some(drag.tool);
        }
    }
    if let Some(id) = drag_just_started {
        state.slides.retain(|s| s.id != id);
    }

    let mut next_hovered: Option<Page> = None;
    let mut next_hovered_close: Option<TabKey> = None;
    let mut next_hovered_plus = false;
    let mut next_hovered_list = false;
    let mut next_list_open = false;
    let mut viewport_rect = Rect::new(0.0, 0.0, 0.0, 0.0);
    let mut over_strip = false;
    let mut next_known: Vec<(TabKey, f32)> = Vec::with_capacity(tabs.len());
    let mut auto_scrolled = false;

    let (_, bar_resp) = ui
        .row()
        .w_fill()
        .h(TAB_BAR_H)
        .pl(TAB_INSET)
        .pr(TAB_RIGHT_INSET)
        .items_center()
        .children_with_response(|ui| {
            leading(ui);

            let (home_pressed, home_clicked, home_hovered) =
                home_tab(ui, effective_page == Page::Home, any_dragging);
            if home_hovered && !any_dragging {
                next_hovered = Some(Page::Home);
            }
            if home_pressed || home_clicked {
                state.marked.clear();
                state.anchor = None;
                state.width_lock = None;
                ev.activate = Some(Page::Home);
                effective_page = Page::Home;
            }

            // Divider between Home and the first tool tab (only when un-scrolled and both plain).
            if let Some(&first) = order.first() {
                let home_plain = effective_page != Page::Home && state.hovered != Some(Page::Home);
                let sel = state.selection(&order, effective_page);
                let first_marked = sel.len() > 1 && sel.contains(&first);
                let first_dragged = any_dragging && state.drag.is_some_and(|d| d.tool == first);
                let first_plain = effective_page != Page::Tool(first)
                    && state.hovered != Some(Page::Tool(first))
                    && !first_marked
                    && !first_dragged
                    && state.tab_slide(first, now).abs() < 0.5;
                home_divider(ui, !(state.scroll <= 0.5 && home_plain && first_plain));
            } else {
                ui.row().w(TAB_GAP).children(|_| {});
            }

            // Strip area: row().w_fill().overflow_hidden() fits to 0 width so `available_width()`
            // always converges cleanly on window grow and shrink within the same frame.
            ui.row()
                .w_fill()
                .h(TAB_BAR_H)
                .items_center()
                .overflow_hidden()
                .children(|ui| {
                    let total_room = ui.available_width();
                    let t = ui.theme();
                    let font = Font::ui(t.font_size);
                    let widest = tab_width_limit(total_room);

                    // Measure labels once per pass using CPUI's exact font system.
                    let names = tab_labels(&order);
                    let text_widths: Vec<f32> = names
                        .iter()
                        .map(|n| ui.font_system().measure(font, n))
                        .collect();

                    // Release rapid-close width lock once pointer leaves the tab bar vertically.
                    let outside_bar_y = state.bar_rect.h > 0.0
                        && pointer.is_none_or(|(_, py)| {
                            py < state.bar_rect.y || py >= state.bar_rect.y + state.bar_rect.h
                        });
                    if state.width_lock.is_some() && (outside_bar_y || any_dragging) {
                        let locked_w: Vec<f32> = text_widths
                            .iter()
                            .enumerate()
                            .map(|(i, &tw)| {
                                let lock = state
                                    .width_lock
                                    .filter(|&(idx, _)| idx == i)
                                    .map(|(_, w)| w);
                                measure_tab_width(tw, widest, lock).0
                            })
                            .collect();
                        let natural_w: Vec<f32> = text_widths
                            .iter()
                            .map(|&tw| measure_tab_width(tw, widest, None).0)
                            .collect();
                        state.release_width_lock(&order, &locked_w, &natural_w, now, animate);
                    }

                    let mut full_widths: Vec<f32> = Vec::with_capacity(order.len());
                    let mut elided: Vec<bool> = Vec::with_capacity(order.len());
                    let mut grow: Vec<f32> = Vec::with_capacity(order.len());
                    let mut shown_widths: Vec<f32> = Vec::with_capacity(order.len());
                    for (i, (&id, &tw)) in order.iter().zip(&text_widths).enumerate() {
                        let lock = state
                            .width_lock
                            .filter(|&(idx, _)| idx == i)
                            .map(|(_, w)| w);
                        let (w, is_elided) = measure_tab_width(tw, widest, lock);
                        let g = state.tab_grow(id, now);
                        full_widths.push(w);
                        elided.push(is_elided);
                        grow.push(g);
                        shown_widths.push(if g < 1.0 { w * g } else { w });
                    }

                    // Handle mouse release for an active drag (smooth settle slide back to slot).
                    if !pointer_down && let Some(drag) = state.drag.take() {
                        if drag.moving {
                            suppress_activate = true;
                            if let Some(idx) = order.iter().position(|&id| id == drag.tool) {
                                let (lo, hi) =
                                    state.dragged_block_range(&order, effective_page, drag, idx);
                                let left = state.dragged_tab_left(
                                    idx,
                                    (lo, hi),
                                    drag.grab,
                                    drag.last_x,
                                    &shown_widths,
                                );
                                let delta = left - tab_slot(&shown_widths, idx);
                                for &moved in &order[lo..=hi] {
                                    state.slide_tab(moved, delta, now, animate);
                                }
                            }
                        } else if drag.grouped {
                            // Clicked a multi-selected tab without dragging: collapse selection.
                            state.marked.clear();
                            state.anchor = Some(drag.tool);
                        }
                        any_dragging = false;
                    }

                    // Compute strip overflow & viewport width before drag reordering & scrolling.
                    let content_w: f32 = shown_widths.iter().map(|w| w + TAB_GAP).sum();
                    let tabs_visual_w = (content_w - TAB_GAP).max(0.0);
                    let overflow = !order.is_empty() && content_w + BUTTON_SIZE > total_room + 0.5;
                    let view_w = if overflow {
                        (total_room - OVERFLOW_BTN_GAP - 2.0 * BUTTON_SIZE - TAB_LIST_GAP).max(0.0)
                    } else {
                        total_room
                    };
                    let max_scroll = if overflow {
                        (tabs_visual_w - view_w).max(0.0)
                    } else {
                        0.0
                    };
                    state.overflow = overflow;
                    state.view_w = view_w;
                    state.tabs_visual_w = tabs_visual_w;
                    state.content_w = content_w;

                    // Advance active drag: gather multi-select block, auto-scroll edges, reorder live.
                    if pointer_down
                        && let Some(drag) = state.drag
                        && drag.moving
                    {
                        state.scroll_glide = None;
                        if drag.grouped {
                            let prev_order = order.clone();
                            if state.gather_tab_group(
                                &mut order,
                                &mut shown_widths,
                                effective_page,
                                drag.tool,
                                now,
                                animate,
                            ) {
                                order_changed = true;
                                realign_by_order(
                                    &prev_order,
                                    &order,
                                    &mut full_widths,
                                    &mut elided,
                                    &mut grow,
                                );
                            }
                        }
                        if state.edge_auto_scroll(drag.last_x, dt, max_scroll)
                            || state.wants_edge_scroll(drag.last_x, max_scroll)
                        {
                            auto_scrolled = true;
                        }
                        let prev_order = order.clone();
                        if state.reorder_dragged_tab(
                            &mut order,
                            &mut shown_widths,
                            effective_page,
                            drag.last_x,
                            now,
                            animate,
                        ) {
                            order_changed = true;
                            realign_by_order(
                                &prev_order,
                                &order,
                                &mut full_widths,
                                &mut elided,
                                &mut grow,
                            );
                        }
                    }

                    // Apply mouse wheel scrolling over the strip.
                    if wheel != 0.0 && state.was_over_strip && max_scroll > 0.5 && !any_dragging {
                        state.apply_wheel(wheel, max_scroll, now, animate);
                    }

                    // Reveal newly activated tab (with TAB_FADE margin when overflowing).
                    if !any_dragging && state.revealed != Some(effective_page) {
                        if let Page::Tool(active_id) = effective_page
                            && let Some(idx) = order.iter().position(|&id| id == active_id)
                            && view_w > 0.0
                        {
                            let start = tab_slot(&shown_widths, idx);
                            let end = start + shown_widths[idx];
                            let margin = if overflow { TAB_FADE } else { 0.0 };
                            let mut target = state.scroll;
                            if start - margin < target {
                                target = (start - margin).max(0.0);
                            } else if end + margin > target + view_w {
                                target = (end + margin - view_w).min(max_scroll);
                            }
                            let delta = target - state.scroll;
                            if delta.abs() > 0.5 {
                                if grow[idx] < 1.0 {
                                    // Follow growing tab directly without double easing.
                                    state.scroll = target;
                                    state.scroll_glide = None;
                                } else {
                                    state.glide_scroll_to(target, max_scroll, now, animate);
                                }
                                // Keep pending press grab anchored if reveal scrolled under cursor.
                                if let Some(drag) = &mut state.drag
                                    && !drag.moving
                                {
                                    drag.grab = (drag.grab + delta).clamp(0.0, full_widths[idx]);
                                }
                            }
                            if grow[idx] >= 1.0 {
                                state.revealed = Some(effective_page);
                            }
                        } else {
                            state.revealed = Some(effective_page);
                        }
                    }

                    state.step_scroll(max_scroll, now);
                    let scroll_snapped = snap_scroll(state.scroll, ui.scale_factor());

                    // Trailing offset so the `+` button glides smoothly with closing/sliding tabs.
                    let trailing = {
                        let last = order.last().map_or(0.0, |&id| state.tab_slide(id, now));
                        let ghosts = state.closing.iter().map(|g| {
                            let shrink = g.width * (1.0 - g.clock.progress(now));
                            g.left + shrink + TAB_GAP - content_w
                        });
                        ghosts.fold(last, f32::max).max(0.0)
                    };

                    let selection = state.selection(&order, effective_page);
                    let multi_selected = selection.len() > 1;
                    let lifted_block: Option<(usize, usize, usize, f32)> =
                        state.drag.filter(|d| d.moving).and_then(|drag| {
                            let idx = order.iter().position(|&id| id == drag.tool)?;
                            let (lo, hi) =
                                state.dragged_block_range(&order, effective_page, drag, idx);
                            let left = state.dragged_tab_left(
                                idx,
                                (lo, hi),
                                drag.grab,
                                drag.last_x,
                                &shown_widths,
                            );
                            Some((lo, hi, idx, left - tab_slot(&shown_widths, idx)))
                        });
                    let plain_flags: Vec<bool> = order
                        .iter()
                        .enumerate()
                        .map(|(idx, &id)| {
                            let in_lifted =
                                lifted_block.is_some_and(|(lo, hi, _, _)| (lo..=hi).contains(&idx));
                            effective_page != Page::Tool(id)
                                && (any_dragging || state.hovered != Some(Page::Tool(id)))
                                && !in_lifted
                                && !(multi_selected && selection.contains(&id))
                        })
                        .collect();

                    // Re-fetch names aligned with `order` in case drag reordered `order`.
                    let ordered_names: Vec<String> = if order_changed {
                        tab_labels(&order)
                    } else {
                        names
                    };

                    // Record rendered widths for next pass's open/close change detection.
                    for (&id, &w) in order.iter().zip(&full_widths) {
                        next_known.push((id, w));
                    }

                    // Viewport stack: ghosts -> non-dragged tabs & dividers -> lifted dragged tab
                    // -> `+` button (when not overflowing) -> 24 px quadratic overflow fades.
                    let (_, vp_resp) = ui
                        .stack()
                        .w(view_w)
                        .h(TAB_BAR_H)
                        .items_center()
                        .justify_start()
                        .overflow_hidden()
                        .children_with_response(|ui| {
                            // 1. Closing ghosts fading out in place.
                            for ghost in &state.closing {
                                let fade_alpha = ghost.fade.fade_out(now);
                                if fade_alpha > 0.005 {
                                    ghost_tab(
                                        ui,
                                        ghost.id,
                                        ghost.left - scroll_snapped,
                                        ghost.width,
                                        ghost.active,
                                        fade_alpha,
                                    );
                                }
                            }

                            let mut lifted: Vec<(usize, f32, bool)> = Vec::new();
                            let mut hovered_tab_id: Option<(TabKey, usize, f32)> = None;
                            let mut slot = 0.0;

                            // 2. Non-dragged tabs and sliding dividers.
                            for (i, &id) in order.iter().enumerate() {
                                let cur_slot = slot;
                                slot += shown_widths[i] + TAB_GAP;

                                if let Some((lo, hi, primary_idx, block_delta)) = lifted_block
                                    && (lo..=hi).contains(&i)
                                {
                                    let left_x = cur_slot + block_delta - scroll_snapped
                                        + state.tab_slide(id, now);
                                    lifted.push((i, left_x, i == primary_idx));
                                    continue;
                                }

                                let left_x = cur_slot - scroll_snapped + state.tab_slide(id, now);
                                if i > 0 && plain_flags[i] && plain_flags[i - 1] {
                                    floating_divider(ui, left_x);
                                }

                                let current = effective_page == Page::Tool(id);
                                let marked = !current && multi_selected && selection.contains(&id);
                                let tab_was_hovered =
                                    !any_dragging && state.hovered == Some(Page::Tool(id));
                                let close_was_hovered =
                                    !any_dragging && state.hovered_close == Some(id);

                                let out = ui.key(("tab", id), |ui| {
                                    tool_tab(
                                        ui,
                                        TabView {
                                            id,
                                            name: &ordered_names[i],
                                            full_w: full_widths[i],
                                            grow: grow[i],
                                            left_x,
                                            elided: elided[i],
                                            current,
                                            marked,
                                            being_dragged: false,
                                            any_dragging,
                                            tab_was_hovered,
                                            close_was_hovered,
                                            order: &order,
                                            selection: &selection,
                                            can_reopen,
                                        },
                                        &mut ev,
                                    )
                                });

                                if out.secondary_clicked
                                    && (!multi_selected || !selection.contains(&id))
                                {
                                    state.marked.clear();
                                    state.anchor = Some(id);
                                }
                                if out.tab_hovered && !any_dragging {
                                    next_hovered = Some(Page::Tool(id));
                                    hovered_tab_id = Some((id, i, full_widths[i]));
                                }
                                if out.close_hovered && !any_dragging {
                                    next_hovered_close = Some(id);
                                }

                                if out.closed {
                                    state.pending_width_lock = Some((i, full_widths[i]));
                                    ev.close_tabs = vec![id];
                                } else if pressed_this_pass
                                    && out.pressed
                                    && !out.close_hovered
                                    && state.drag.is_none()
                                    && let Some((px, py)) = pointer
                                {
                                    state.width_lock = None;
                                    if cmd_held {
                                        if let Some(next_page) =
                                            state.toggle_selected(&order, effective_page, id)
                                        {
                                            ev.activate = Some(next_page);
                                            effective_page = next_page;
                                        }
                                    } else if shift_held {
                                        if let Some(next_page) =
                                            state.select_range(&order, effective_page, id)
                                        {
                                            ev.activate = Some(next_page);
                                            effective_page = next_page;
                                        }
                                    } else {
                                        let grouped = multi_selected && selection.contains(&id);
                                        if !grouped {
                                            state.marked.clear();
                                            state.anchor = Some(id);
                                        }
                                        ev.activate = Some(Page::Tool(id));
                                        effective_page = Page::Tool(id);
                                        let grab = if out.rect.w > 0.0 {
                                            (px - out.rect.x).clamp(0.0, full_widths[i])
                                        } else {
                                            full_widths[i] * 0.5
                                        };
                                        state.drag = Some(TabDrag {
                                            tool: id,
                                            grab,
                                            start: (px, py),
                                            last_x: px,
                                            moving: false,
                                            grouped,
                                        });
                                    }
                                } else if out.clicked
                                    && !suppress_activate
                                    && !cmd_held
                                    && !shift_held
                                    && ev.activate.is_none()
                                {
                                    ev.activate = Some(Page::Tool(id));
                                }
                            }

                            // 3. Lifted dragged tab(s) rendered last so they glide above all others.
                            for (i, left_x, is_primary) in lifted {
                                let id = order[i];
                                let _ = ui.key(("tab", id), |ui| {
                                    tool_tab(
                                        ui,
                                        TabView {
                                            id,
                                            name: &ordered_names[i],
                                            full_w: full_widths[i],
                                            grow: 1.0,
                                            left_x,
                                            elided: elided[i],
                                            current: is_primary || effective_page == Page::Tool(id),
                                            marked: !is_primary && multi_selected,
                                            being_dragged: is_primary,
                                            any_dragging: true,
                                            tab_was_hovered: false,
                                            close_was_hovered: false,
                                            order: &order,
                                            selection: &selection,
                                            can_reopen,
                                        },
                                        &mut ev,
                                    )
                                });
                            }

                            // 4. Inline `+` button when not overflowing, smoothly trailing the last tab.
                            if !overflow {
                                let plus_x = (content_w + trailing)
                                    .min((view_w - BUTTON_SIZE).max(0.0))
                                    .round();
                                let r = ui.row().offset(plus_x, 0).children(|ui| {
                                    new_tab_button(ui, state.hovered_plus, any_dragging)
                                });
                                if !any_dragging {
                                    next_hovered_plus = r.hovered();
                                }
                                if r.clicked() {
                                    ev.open_search = true;
                                }
                            }

                            // 5. Soft 24 px quadratic fade gradients on clipped overflow edges.
                            if overflow {
                                edge_fades(ui, view_w, scroll_snapped, max_scroll);
                            }

                            // A tab and its close button share a single middle-click target.
                            if ui.input().middle_pressed {
                                state.middle_pressed = hovered_tab_id.map(|(id, _, _)| id);
                            }
                            if ui.input().middle_released
                                && let Some(pressed_id) = state.middle_pressed.take()
                                && let Some((id, idx, w)) = hovered_tab_id
                                && id == pressed_id
                                && ev.close_tabs.is_empty()
                            {
                                state.pending_width_lock = Some((idx, w));
                                ev.close_tabs = vec![id];
                            }
                        });

                    viewport_rect = vp_resp.rect();
                    over_strip = vp_resp.hovered();

                    // Pinned `+` and `⌄` buttons on the right when overflowing.
                    if overflow {
                        ui.row().w(OVERFLOW_BTN_GAP).children(|_| {});
                        let r = new_tab_button(ui, state.hovered_plus, any_dragging);
                        if !any_dragging {
                            next_hovered_plus = r.hovered();
                        }
                        if r.clicked() {
                            ev.open_search = true;
                        }
                        ui.row().w(TAB_LIST_GAP).children(|_| {});
                        let (list_hov, list_open) = overflow_menu(
                            ui,
                            effective_page,
                            &order,
                            state.hovered_list,
                            state.list_open,
                            can_reopen,
                            any_dragging,
                            &mut ev,
                        );
                        if !any_dragging {
                            next_hovered_list = list_hov;
                        }
                        next_list_open = list_open;
                    }
                });
        });

    if order_changed {
        ev.new_order = Some(order);
    }

    let hover_changed = next_hovered != state.hovered
        || next_hovered_close != state.hovered_close
        || next_hovered_plus != state.hovered_plus
        || next_hovered_list != state.hovered_list
        || next_list_open != state.list_open;

    if hover_changed
        || auto_scrolled
        || state.animating()
        || !ev.close_tabs.is_empty()
        || ev.new_order.is_some()
    {
        ui.request_repaint();
    }

    state.bar_rect = bar_resp.rect();
    state.viewport_rect = viewport_rect;
    state.hovered = next_hovered;
    state.hovered_close = next_hovered_close;
    state.hovered_plus = next_hovered_plus;
    state.hovered_list = next_hovered_list;
    state.list_open = next_list_open;
    state.was_over_strip = over_strip;
    state.known = Some(next_known);
    state.last_active = match effective_page {
        Page::Tool(id) => Some(id),
        Page::Home => None,
    };
    ui.local_mut(state_key, TabBarState::default, |kept| *kept = state);

    ev
}

/// Labels of the open tabs. When a tool has multiple instances, each label carries its ordinal
/// (`二维码模板 · 2`) so parallel tabs can be told apart at a glance.
fn tab_labels(order: &[TabKey]) -> Vec<String> {
    order
        .iter()
        .map(|&key| {
            let base = i18n::msg(meta(key.tool).name_id).to_string();
            let siblings = order.iter().filter(|other| other.tool == key.tool).count();
            if siblings > 1 {
                format!("{base} · {}", key.ordinal())
            } else {
                base
            }
        })
        .collect()
}

/// Reorders parallel per-tab arrays (`full_widths`, `elided`, `grow`) from `original` order to
/// `new_order` after drag reordering or group gathering.
fn realign_by_order(
    original: &[TabKey],
    new_order: &[TabKey],
    full_widths: &mut Vec<f32>,
    elided: &mut Vec<bool>,
    grow: &mut Vec<f32>,
) {
    let old_w = full_widths.clone();
    let old_e = elided.clone();
    let old_g = grow.clone();
    full_widths.clear();
    elided.clear();
    grow.clear();
    for id in new_order {
        if let Some(pos) = original.iter().position(|t| t == id) {
            full_widths.push(old_w[pos]);
            elided.push(old_e[pos]);
            grow.push(old_g[pos]);
        }
    }
}
