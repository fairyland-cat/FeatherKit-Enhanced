//! Tab bar interaction state: cursor-following drag reorder, neighbor slide animations,
//! edge auto-scroll, multi-select (`Ctrl`/`Shift` click), open/close transitions, and rapid-close
//! width locking (aligned with Winc's `app/workspace/tab_drag.rs` and `files.rs`).

use std::time::Duration;

use cpui::Rect;

use crate::app::{Page, TabKey};

use super::motion::{
    Clock, EXIT_FADE, SCROLL_GLIDE, ScrollGlide, TAB_GAP, TAB_SLIDE, TabGhost, TabSlide,
    close_shifts,
};

/// Pointer movement in logical pixels before a tab press becomes a reorder drag (Winc `THRESHOLD`).
pub(super) const DRAG_THRESHOLD: f32 = 4.0;
/// Distance from either edge of the tab viewport that activates drag auto-scroll (Winc `EDGE`).
const EDGE_ZONE: f32 = 32.0;
/// Maximum edge auto-scroll velocity in logical pixels per second (equivalent to Winc's
/// `EDGE_SPEED = 10.0` px/frame at 60 Hz).
const EDGE_SPEED_PER_SEC: f32 = 600.0;
/// Threshold separating fine trackpad pixel deltas from notched mouse-wheel ticks.
const WHEEL_GLIDE_THRESHOLD: f32 = 24.0;

/// Active press/drag tracking for a tool tab.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct TabDrag {
    pub(super) tool: TabKey,
    /// Pointer X minus the grabbed tab's left edge at press time.
    pub(super) grab: f32,
    /// Pointer position when the press began.
    pub(super) start: (f32, f32),
    /// Latest pointer X observed while dragging (retained if pointer exits window before release).
    pub(super) last_x: f32,
    /// Whether pointer movement has crossed [`DRAG_THRESHOLD`].
    pub(super) moving: bool,
    /// Whether the press landed on a tab inside a multi-selection.
    pub(super) grouped: bool,
}

/// Persistent UI-local state of the tab bar across frames.
#[derive(Clone, Default)]
pub(super) struct TabBarState {
    pub(super) scroll: f32,
    pub(super) scroll_glide: Option<ScrollGlide>,
    pub(super) viewport_rect: Rect,
    pub(super) bar_rect: Rect,
    pub(super) view_w: f32,
    pub(super) tabs_visual_w: f32,
    pub(super) content_w: f32,
    pub(super) overflow: bool,
    pub(super) hovered: Option<Page>,
    pub(super) hovered_close: Option<TabKey>,
    pub(super) hovered_plus: bool,
    pub(super) hovered_list: bool,
    pub(super) list_open: bool,
    pub(super) revealed: Option<Page>,
    pub(super) was_over_strip: bool,
    pub(super) drag: Option<TabDrag>,
    pub(super) slides: Vec<TabSlide>,
    pub(super) closing: Vec<TabGhost>,
    pub(super) opening: Vec<(TabKey, Clock)>,
    /// Previous pass's open tabs and rendered widths, used to detect single-tab open/close.
    pub(super) known: Option<Vec<(TabKey, f32)>>,
    pub(super) last_active: Option<TabKey>,
    /// Temporarily locks the width of a tab sliding into a mouse-closed slot so consecutive
    /// clicks on `×` or middle-clicks hit the next tab without moving the mouse.
    pub(super) width_lock: Option<(usize, f32)>,
    pub(super) pending_width_lock: Option<(usize, f32)>,
    /// Multi-selected tabs (`Ctrl+Click` / `Shift+Click`, Winc `TabBar::marked`).
    pub(super) marked: Vec<TabKey>,
    /// Anchor tab for `Shift+Click` range selection.
    pub(super) anchor: Option<TabKey>,
    /// Tab under the pointer when the middle mouse button went down.
    pub(super) middle_pressed: Option<TabKey>,
    pub(super) last_time: Duration,
}

impl TabBarState {
    /// Removes completed animations as of `now`.
    pub(super) fn settle(&mut self, now: Duration) {
        self.slides.retain(|s| !s.clock.done(now));
        self.closing.retain(|g| !g.clock.done(now));
        self.opening.retain(|(_, c)| !c.done(now));
        if self.scroll_glide.is_some_and(|g| g.done(now)) {
            self.scroll_glide = None;
        }
    }

    /// Returns whether any tab animation or scroll glide still needs subsequent frames.
    pub(super) fn animating(&self) -> bool {
        !self.slides.is_empty()
            || !self.closing.is_empty()
            || !self.opening.is_empty()
            || self.scroll_glide.is_some()
    }

    /// Returns whether a tab reorder drag is actively moving.
    pub(super) fn is_dragging(&self) -> bool {
        self.drag.is_some_and(|d| d.moving)
    }

    /// Returns the active tab selection in display order (Winc `App::tab_selection`).
    pub(super) fn selection(&self, tabs: &[TabKey], page: Page) -> Vec<TabKey> {
        let active = match page {
            Page::Tool(id) => Some(id),
            Page::Home => None,
        };
        if self.marked.len() > 1 && active.is_some_and(|a| self.marked.contains(&a)) {
            return tabs
                .iter()
                .copied()
                .filter(|id| self.marked.contains(id))
                .collect();
        }
        active.into_iter().collect()
    }

    /// Toggles `target` in the multi-selection (`Ctrl+Click`, Winc `toggle_tab_selected`).
    /// Returns the page that should become active.
    pub(super) fn toggle_selected(
        &mut self,
        tabs: &[TabKey],
        page: Page,
        target: TabKey,
    ) -> Option<Page> {
        if !tabs.contains(&target) {
            return None;
        }
        let mut marked = self.selection(tabs, page);
        self.anchor = Some(target);
        if let Some(pos) = marked.iter().position(|&id| id == target) {
            if marked.len() == 1 {
                return None;
            }
            marked.remove(pos);
            let next = marked.last().copied();
            self.marked = marked;
            if page == Page::Tool(target) {
                return next.map(Page::Tool);
            }
            None
        } else {
            marked.push(target);
            self.marked = marked;
            Some(Page::Tool(target))
        }
    }

    /// Selects the contiguous range from `anchor` (or active tab) to `target` (`Shift+Click`,
    /// Winc `select_tab_range`).
    pub(super) fn select_range(
        &mut self,
        tabs: &[TabKey],
        page: Page,
        target: TabKey,
    ) -> Option<Page> {
        let to = tabs.iter().position(|&id| id == target)?;
        let active_idx = match page {
            Page::Tool(id) => tabs.iter().position(|&t| t == id),
            Page::Home => None,
        };
        let from = self
            .anchor
            .and_then(|a| tabs.iter().position(|&id| id == a))
            .or(active_idx)
            .unwrap_or(to);
        self.anchor = Some(tabs[from]);
        self.marked = tabs[from.min(to)..=from.max(to)].to_vec();
        Some(Page::Tool(target))
    }

    /// Starts (or smoothly chains) a slide animation moving `id` from `from` px offset to `0`.
    pub(super) fn slide_tab(&mut self, id: TabKey, from: f32, now: Duration, animate: bool) {
        let total = from + self.tab_slide(id, now);
        self.slides.retain(|s| s.id != id);
        if animate && total.abs() > 0.5 {
            self.slides.push(TabSlide {
                id,
                from: total,
                clock: Clock::new(now, TAB_SLIDE),
            });
        }
    }

    /// Current horizontal slide offset of `id` in logical pixels.
    pub(super) fn tab_slide(&self, id: TabKey, now: Duration) -> f32 {
        self.slides
            .iter()
            .find(|s| s.id == id)
            .map_or(0.0, |s| s.clock.between(now, s.from, 0.0))
    }

    /// Current open-grow ratio (`0.0..=1.0`) of `id`.
    pub(super) fn tab_grow(&self, id: TabKey, now: Duration) -> f32 {
        self.opening
            .iter()
            .find(|(o, _)| *o == id)
            .map_or(1.0, |(_, c)| c.progress(now))
    }

    /// Detects single-tab opens and closes compared to the previous pass and starts Winc-style
    /// open-grow and close-ghost/collapse animations.
    pub(super) fn detect_tab_changes(&mut self, tabs: &[TabKey], now: Duration, animate: bool) {
        let pending_lock = self.pending_width_lock.take();
        if let Some(prev) = &self.known {
            let prev_ids: Vec<TabKey> = prev.iter().map(|&(id, _)| id).collect();
            let added: Vec<TabKey> = tabs
                .iter()
                .copied()
                .filter(|id| !prev_ids.contains(id))
                .collect();
            let removed: Vec<TabKey> = prev_ids
                .iter()
                .copied()
                .filter(|id| !tabs.contains(id))
                .collect();

            if added.len() == 1 && removed.is_empty() {
                self.width_lock = None;
                if animate {
                    let id = added[0];
                    self.opening.retain(|(o, _)| *o != id);
                    self.opening.push((id, Clock::new(now, TAB_SLIDE)));
                }
            } else if removed.len() == 1 && added.is_empty() {
                let closed_id = removed[0];
                if let Some(old_idx) = prev.iter().position(|&(id, _)| id == closed_id) {
                    let prev_widths: Vec<f32> = prev.iter().map(|&(_, w)| w).collect();
                    let old_left: f32 = prev_widths[..old_idx].iter().map(|w| w + TAB_GAP).sum();
                    let old_width = prev_widths[old_idx];

                    // Apply rapid-close width lock only when closed via mouse button and a right
                    // neighbor slides into the vacated slot.
                    self.width_lock =
                        pending_lock.filter(|&(idx, _)| idx == old_idx && old_idx < tabs.len());

                    if animate {
                        let fade = Clock::new(now, EXIT_FADE);
                        let slide_clock = fade.then(TAB_SLIDE);
                        self.closing.push(TabGhost {
                            id: closed_id,
                            left: old_left,
                            width: old_width,
                            active: self.last_active == Some(closed_id),
                            fade,
                            clock: slide_clock,
                        });
                        for (old_pos, from) in close_shifts(&prev_widths, old_idx, self.width_lock)
                        {
                            let moved_id = prev[old_pos].0;
                            let current = self.tab_slide(moved_id, now);
                            self.slides.retain(|s| s.id != moved_id);
                            self.slides.push(TabSlide {
                                id: moved_id,
                                from: from + current,
                                clock: slide_clock,
                            });
                        }
                    }
                }
            } else if !added.is_empty() || !removed.is_empty() {
                // Multi-tab close, startup restore, or cap eviction: avoid stale locks.
                self.width_lock = None;
                if added.len() == 1 && animate {
                    let id = added[0];
                    self.opening.retain(|(o, _)| *o != id);
                    self.opening.push((id, Clock::new(now, TAB_SLIDE)));
                }
            } else {
                // Order unchanged in membership: restore pending lock if close hasn't landed yet.
                self.pending_width_lock = pending_lock;
            }
        }
        self.opening.retain(|(id, _)| tabs.contains(id));
        self.slides.retain(|s| tabs.contains(&s.id));
        self.marked.retain(|id| tabs.contains(id));
    }

    /// Releases `width_lock` when the pointer leaves the tab bar vertically, sliding shifted tabs
    /// smoothly back to their natural widths.
    pub(super) fn release_width_lock(
        &mut self,
        tabs: &[TabKey],
        locked_widths: &[f32],
        natural_widths: &[f32],
        now: Duration,
        animate: bool,
    ) {
        if self.width_lock.take().is_none() {
            return;
        }
        if locked_widths.len() != tabs.len() || natural_widths.len() != tabs.len() {
            return;
        }
        let slot = |w: &[f32], i: usize| -> f32 { w[..i].iter().map(|v| v + TAB_GAP).sum() };
        for (i, &id) in tabs.iter().enumerate() {
            let delta = slot(locked_widths, i) - slot(natural_widths, i);
            if delta.abs() > 0.5 {
                self.slide_tab(id, delta, now, animate);
            }
        }
    }

    /// Applies wheel scroll delta `wheel` with Winc-style glide for notched wheels and immediate
    /// response for fine trackpad steps.
    pub(super) fn apply_wheel(
        &mut self,
        wheel: f32,
        max_scroll: f32,
        now: Duration,
        animate: bool,
    ) {
        if max_scroll <= 0.5 || wheel == 0.0 {
            return;
        }
        if !animate || wheel.abs() < WHEEL_GLIDE_THRESHOLD {
            self.scroll_glide = None;
            self.scroll = (self.scroll + wheel).clamp(0.0, max_scroll);
            return;
        }
        if let Some(glide) = &mut self.scroll_glide
            && glide.extend(now, wheel, max_scroll)
        {
            return;
        }
        let target = (self.scroll + wheel).clamp(0.0, max_scroll);
        if (target - self.scroll).abs() > 0.5 {
            self.scroll_glide = Some(ScrollGlide {
                from: self.scroll,
                to: target,
                clock: Clock::new(now, SCROLL_GLIDE),
            });
        }
    }

    /// Smoothly reveals a target scroll position (used when switching to an off-screen tab).
    pub(super) fn glide_scroll_to(
        &mut self,
        target: f32,
        max_scroll: f32,
        now: Duration,
        animate: bool,
    ) {
        let target = target.clamp(0.0, max_scroll);
        if !animate || (target - self.scroll).abs() <= 0.5 {
            self.scroll = target;
            self.scroll_glide = None;
            return;
        }
        self.scroll_glide = Some(ScrollGlide {
            from: self.scroll,
            to: target,
            clock: Clock::new(now, SCROLL_GLIDE),
        });
    }

    /// Advances an active scroll glide to `now` and clamps `scroll` to `max_scroll`.
    pub(super) fn step_scroll(&mut self, max_scroll: f32, now: Duration) {
        if let Some(glide) = self.scroll_glide {
            self.scroll = glide.value(now).clamp(0.0, max_scroll);
            if glide.done(now) {
                self.scroll_glide = None;
            }
        } else {
            self.scroll = self.scroll.clamp(0.0, max_scroll);
        }
    }

    /// Tabs moving together during `drag` (either the active multi-selection or just `drag.tool`).
    pub(super) fn dragged_block(&self, tabs: &[TabKey], page: Page, drag: TabDrag) -> Vec<TabKey> {
        if drag.grouped {
            let selection = self.selection(tabs, page);
            if selection.contains(&drag.tool) {
                return selection;
            }
        }
        vec![drag.tool]
    }

    /// Gathers multi-selected tabs contiguously around `drag_id`, sliding displaced tabs smoothly
    /// into place (Winc `gather_tab_group`). Returns `true` if the order changed.
    pub(super) fn gather_tab_group(
        &mut self,
        order: &mut [TabKey],
        widths: &mut [f32],
        page: Page,
        drag_id: TabKey,
        now: Duration,
        animate: bool,
    ) -> bool {
        if order.len() != widths.len() {
            return false;
        }
        let group = self.selection(order, page);
        if group.len() <= 1 || !group.contains(&drag_id) {
            return false;
        }
        let before: Vec<(TabKey, f32)> = (0..order.len())
            .map(|i| (order[i], tab_slot(widths, i)))
            .collect();
        let mut target_order: Vec<TabKey> = before
            .iter()
            .map(|&(id, _)| id)
            .filter(|id| *id == drag_id || !group.contains(id))
            .collect();
        let Some(at) = target_order.iter().position(|&id| id == drag_id) else {
            return false;
        };
        target_order.splice(at..=at, group.iter().copied());

        if target_order == order {
            return false;
        }
        for (target_idx, &want) in target_order.iter().enumerate() {
            if let Some(cur) = order.iter().position(|&id| id == want)
                && cur != target_idx
            {
                move_in_slice(order, cur, target_idx);
                move_in_slice(widths, cur, target_idx);
            }
        }
        for (other, old_slot) in before {
            if other == drag_id {
                continue;
            }
            if let Some(new_idx) = order.iter().position(|&id| id == other) {
                let delta = old_slot - tab_slot(widths, new_idx);
                if delta.abs() > 0.5 {
                    self.slide_tab(other, delta, now, animate);
                }
            }
        }
        true
    }

    /// Contiguous `(lo, hi)` index range of the dragged tab (or gathered multi-select block).
    pub(super) fn dragged_block_range(
        &self,
        order: &[TabKey],
        page: Page,
        drag: TabDrag,
        index: usize,
    ) -> (usize, usize) {
        let block = self.dragged_block(order, page, drag);
        let indices: Vec<usize> = block
            .iter()
            .filter_map(|&id| order.iter().position(|&t| t == id))
            .collect();
        let (Some(&min_i), Some(&max_i)) = (indices.iter().min(), indices.iter().max()) else {
            return (index, index);
        };
        if max_i - min_i + 1 == indices.len() {
            (min_i, max_i)
        } else {
            (index, index)
        }
    }

    /// Left edge of the grabbed tab at `index` in content coordinates, clamped so the dragged tab
    /// (or gathered multi-select block `lo..=hi`) stays within both the tab strip and the visible
    /// viewport (Winc `dragged_tab_left`).
    pub(super) fn dragged_tab_left(
        &self,
        index: usize,
        (lo, hi): (usize, usize),
        grab: f32,
        pointer_x: f32,
        widths: &[f32],
    ) -> f32 {
        let visual_w: f32 = if widths.is_empty() {
            0.0
        } else {
            widths.iter().sum::<f32>() + TAB_GAP * (widths.len() - 1) as f32
        };
        let lead: f32 = widths[lo..index].iter().map(|w| w + TAB_GAP).sum();
        let tail: f32 = widths[index..=hi].iter().map(|w| w + TAB_GAP).sum::<f32>() - TAB_GAP;
        let left = pointer_x - grab - self.viewport_rect.x + self.scroll;
        let low = self.scroll + lead;
        let high = (visual_w - tail)
            .min(self.scroll + self.view_w - tail)
            .max(low);
        left.clamp(low, high)
    }

    /// Live edge-vs-center drag reordering (Winc `reorder_dragged_tab`).
    ///
    /// Swaps neighbors in a loop whenever the dragged tab/block's leading edge crosses a neighbor's
    /// midpoint, starting a cubic ease-out slide on every displaced neighbor. Returns `true` if
    /// `order` changed.
    pub(super) fn reorder_dragged_tab(
        &mut self,
        order: &mut [TabKey],
        widths: &mut [f32],
        page: Page,
        pointer_x: f32,
        now: Duration,
        animate: bool,
    ) -> bool {
        let Some(drag) = self.drag.filter(|d| d.moving) else {
            return false;
        };
        if order.len() != widths.len() {
            return false;
        }
        let Some(index) = order.iter().position(|&id| id == drag.tool) else {
            self.drag = None;
            return false;
        };

        let (mut lo, mut hi) = self.dragged_block_range(order, page, drag, index);
        let span = |w: &[f32], from: usize, to: usize| -> f32 {
            w[from..to].iter().map(|v| v + TAB_GAP).sum()
        };
        let left = self.dragged_tab_left(index, (lo, hi), drag.grab, pointer_x, widths);
        let block_left = left - span(widths, lo, index);
        let block_right = left + span(widths, index, hi + 1) - TAB_GAP;
        let shift = span(widths, lo, hi + 1);
        let mut changed = false;

        loop {
            let (from, to, offset) = if lo > 0 && block_left < tab_center(widths, lo - 1) {
                (lo - 1, hi, -shift)
            } else if hi + 1 < widths.len() && block_right > tab_center(widths, hi + 1) {
                (hi + 1, lo, shift)
            } else {
                break;
            };
            let other = order[from];
            move_in_slice(order, from, to);
            move_in_slice(widths, from, to);
            self.slide_tab(other, offset, now, animate);
            if from < lo {
                (lo, hi) = (lo - 1, hi - 1);
            } else {
                (lo, hi) = (lo + 1, hi + 1);
            }
            changed = true;
        }
        changed
    }

    /// Returns whether the pointer is currently inside an edge auto-scroll zone with remaining
    /// scroll headroom (independent of `dt`, so multi-pass frames always keep requesting repaints).
    pub(super) fn wants_edge_scroll(&self, pointer_x: f32, max_scroll: f32) -> bool {
        if !self.is_dragging() || max_scroll <= 0.5 || self.view_w <= 0.0 {
            return false;
        }
        let vx = self.viewport_rect.x;
        let vr = vx + self.view_w;
        (pointer_x < vx + EDGE_ZONE && self.scroll > 0.001)
            || (pointer_x > vr - EDGE_ZONE && self.scroll < max_scroll - 0.001)
    }

    /// Auto-scrolls the tab strip while dragging within [`EDGE_ZONE`] of either viewport edge
    /// (Winc `tab_drag_tick`). Returns `true` when `scroll` changed.
    pub(super) fn edge_auto_scroll(&mut self, pointer_x: f32, dt: f32, max_scroll: f32) -> bool {
        if !self.is_dragging() || max_scroll <= 0.5 || dt <= 0.0 || self.view_w <= 0.0 {
            return false;
        }
        let vx = self.viewport_rect.x;
        let vr = vx + self.view_w;
        let push = if pointer_x < vx + EDGE_ZONE {
            pointer_x - (vx + EDGE_ZONE)
        } else if pointer_x > vr - EDGE_ZONE {
            pointer_x - (vr - EDGE_ZONE)
        } else {
            0.0
        };
        if push == 0.0 {
            return false;
        }
        let delta = push.clamp(-EDGE_ZONE, EDGE_ZONE) / EDGE_ZONE * EDGE_SPEED_PER_SEC * dt;
        let next = (self.scroll + delta).clamp(0.0, max_scroll);
        if (next - self.scroll).abs() <= 0.001 {
            return false;
        }
        self.scroll = next;
        self.scroll_glide = None;
        true
    }
}

/// Content-space left edge of the tab at `index`.
pub(super) fn tab_slot(widths: &[f32], index: usize) -> f32 {
    widths[..index].iter().map(|w| w + TAB_GAP).sum()
}

/// Content-space horizontal center of the tab at `index`.
fn tab_center(widths: &[f32], index: usize) -> f32 {
    tab_slot(widths, index) + widths[index] * 0.5
}

/// Moves element at `from` to `to` in-place while preserving relative order of all other items.
fn move_in_slice<T: Copy>(slice: &mut [T], from: usize, to: usize) {
    if from < to {
        slice[from..=to].rotate_left(1);
    } else if from > to {
        slice[to..=from].rotate_right(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::ToolId;

    fn state_for_strip(view_w: f32) -> TabBarState {
        TabBarState {
            viewport_rect: Rect::new(100.0, 40.0, view_w, 40.0),
            view_w,
            ..TabBarState::default()
        }
    }

    #[test]
    fn drag_reorders_across_multiple_neighbors_in_one_frame_without_bounce() {
        let mut s = state_for_strip(600.0);
        let mut order = vec![
            TabKey::from(ToolId::Hash),
            TabKey::from(ToolId::Uuid),
            TabKey::from(ToolId::Jwt),
        ];
        let mut widths = vec![100.0, 100.0, 100.0];
        let now = Duration::from_millis(100);
        // Grab tab 0 (Hash, 0..100) at local x=50 (screen x=150).
        s.drag = Some(TabDrag {
            tool: TabKey::from(ToolId::Hash),
            grab: 50.0,
            start: (150.0, 60.0),
            last_x: 150.0,
            moving: true,
            grouped: false,
        });

        // Fast flick to screen x=360: dragged left=210, dragged right=310 -> past both centers
        // (154 and 258), so Hash moves directly to index 2 and both neighbors get slide animations!
        let changed = s.reorder_dragged_tab(
            &mut order,
            &mut widths,
            Page::Tool(TabKey::from(ToolId::Hash)),
            360.0,
            now,
            true,
        );
        assert!(changed);
        assert_eq!(
            order,
            vec![
                TabKey::from(ToolId::Uuid),
                TabKey::from(ToolId::Jwt),
                TabKey::from(ToolId::Hash)
            ]
        );
        assert!((s.tab_slide(TabKey::from(ToolId::Uuid), now) - 104.0).abs() < 0.5);
        assert!((s.tab_slide(TabKey::from(ToolId::Jwt), now) - 104.0).abs() < 0.5);

        // Staying near the boundary does not oscillate back.
        let bounced = s.reorder_dragged_tab(
            &mut order,
            &mut widths,
            Page::Tool(TabKey::from(ToolId::Hash)),
            355.0,
            now,
            true,
        );
        assert!(!bounced);
        assert_eq!(
            order,
            vec![
                TabKey::from(ToolId::Uuid),
                TabKey::from(ToolId::Jwt),
                TabKey::from(ToolId::Hash)
            ]
        );
    }

    #[test]
    fn multi_select_gathers_and_moves_as_contiguous_block() {
        let mut s = state_for_strip(600.0);
        let mut order = vec![
            TabKey::from(ToolId::Hash),
            TabKey::from(ToolId::Uuid),
            TabKey::from(ToolId::Jwt),
            TabKey::from(ToolId::Url),
        ];
        let mut widths = vec![100.0, 100.0, 100.0, 100.0];
        let now = Duration::from_millis(200);

        // Select Hash (active) and Jwt via Ctrl+Click.
        let page = s
            .toggle_selected(
                &order,
                Page::Tool(TabKey::from(ToolId::Hash)),
                TabKey::from(ToolId::Jwt),
            )
            .unwrap();
        assert_eq!(page, Page::Tool(TabKey::from(ToolId::Jwt)));
        assert_eq!(
            s.selection(&order, page),
            vec![TabKey::from(ToolId::Hash), TabKey::from(ToolId::Jwt)]
        );

        // Gather around Jwt: Hash slides right next to Jwt, Uuid slides left.
        assert!(s.gather_tab_group(
            &mut order,
            &mut widths,
            page,
            TabKey::from(ToolId::Jwt),
            now,
            true
        ));
        assert_eq!(
            order,
            vec![
                TabKey::from(ToolId::Uuid),
                TabKey::from(ToolId::Hash),
                TabKey::from(ToolId::Jwt),
                TabKey::from(ToolId::Url)
            ]
        );
        assert!(s.tab_slide(TabKey::from(ToolId::Uuid), now) > 50.0);
        assert!(s.tab_slide(TabKey::from(ToolId::Hash), now) < -50.0);

        // Drag the gathered block (Hash + Jwt) past Url's center (354).
        s.drag = Some(TabDrag {
            tool: TabKey::from(ToolId::Jwt),
            grab: 50.0,
            start: (358.0, 60.0),
            last_x: 358.0,
            moving: true,
            grouped: true,
        });
        assert!(s.reorder_dragged_tab(&mut order, &mut widths, page, 450.0, now, true));
        assert_eq!(
            order,
            vec![
                TabKey::from(ToolId::Uuid),
                TabKey::from(ToolId::Url),
                TabKey::from(ToolId::Hash),
                TabKey::from(ToolId::Jwt)
            ]
        );
    }

    #[test]
    fn edge_auto_scroll_moves_near_left_and_right_edges() {
        let mut s = state_for_strip(300.0);
        s.overflow = true;
        s.tabs_visual_w = 600.0;
        s.drag = Some(TabDrag {
            tool: TabKey::from(ToolId::Hash),
            grab: 40.0,
            start: (140.0, 60.0),
            last_x: 395.0,
            moving: true,
            grouped: false,
        });
        assert!(s.edge_auto_scroll(395.0, 0.05, 300.0));
        assert!(s.scroll > 0.0);
        let right_scrolled = s.scroll;
        assert!(s.edge_auto_scroll(105.0, 0.05, 300.0));
        assert!(s.scroll < right_scrolled);
    }

    #[test]
    fn detect_tab_changes_triggers_open_grow_and_close_ghost_with_width_lock() {
        let mut s = TabBarState::default();
        let t0 = Duration::from_millis(100);
        s.known = Some(vec![
            (TabKey::from(ToolId::Hash), 140.0),
            (TabKey::from(ToolId::Uuid), 100.0),
        ]);
        s.last_active = Some(TabKey::from(ToolId::Hash));

        // Adding one tab starts open-grow animation.
        s.detect_tab_changes(
            &[
                TabKey::from(ToolId::Hash),
                TabKey::from(ToolId::Uuid),
                TabKey::from(ToolId::Jwt),
            ],
            t0,
            true,
        );
        assert_eq!(s.opening.len(), 1);
        assert_eq!(s.tab_grow(TabKey::from(ToolId::Jwt), t0), 0.0);
        assert_eq!(s.tab_grow(TabKey::from(ToolId::Jwt), t0 + TAB_SLIDE), 1.0);

        // Mouse-closing tab 0 spawns ghost + width lock + right-neighbor slide.
        s.known = Some(vec![
            (TabKey::from(ToolId::Hash), 140.0),
            (TabKey::from(ToolId::Uuid), 100.0),
        ]);
        s.pending_width_lock = Some((0, 140.0));
        s.detect_tab_changes(&[TabKey::from(ToolId::Uuid)], t0, true);
        assert_eq!(s.width_lock, Some((0, 140.0)));
        assert_eq!(s.closing.len(), 1);
        assert_eq!(s.closing[0].id, TabKey::from(ToolId::Hash));
        assert!((s.tab_slide(TabKey::from(ToolId::Uuid), t0) - 144.0).abs() < 0.5);
    }
}
