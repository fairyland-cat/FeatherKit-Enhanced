//! Tab bar timing, easing curves, layout measurements, and scroll glide (aligned with Winc's
//! `app/animation.rs`, `app/scroll/wheel.rs`, and `view/workspace/top_bar.rs`).

use std::time::Duration;

use crate::app::TabKey;
use crate::theme::RADIUS_ROW;

/// Height of the tab bar row (Winc `TOP_BAR`).
pub const TAB_BAR_H: f32 = 40.0;
/// Height of a tab capsule (Winc `TAB_HEIGHT`).
pub(super) const TAB_H: f32 = 26.0;
/// Corner radius of a tab capsule (Winc `RADIUS_TAB`).
pub(super) const TAB_RADIUS: f32 = RADIUS_ROW + 2.0;
/// Gap between adjacent tabs (Winc `TAB_GAP`).
pub(super) const TAB_GAP: f32 = 4.0;
/// Leading inset of the first tab, equal to its top/bottom margin (Winc `TAB_INSET`).
pub(super) const TAB_INSET: f32 = (TAB_BAR_H - TAB_H) / 2.0;
/// Trailing inset on the right edge of the tab bar (Winc `top_bar.right() - 8.0`).
pub(super) const TAB_RIGHT_INSET: f32 = 8.0;
/// Narrowest a tool tab gets (Winc `TAB_WIDTH_MIN`).
pub(super) const TAB_MIN_W: f32 = 80.0;
/// Floor of the maximum tab width (Winc `TAB_WIDTH_MAX`).
pub(super) const TAB_MAX_W: f32 = 180.0;
/// Height of the vertical hairline between two plain tabs (Winc `TAB_DIVIDER`).
pub(super) const TAB_DIVIDER_H: f32 = 14.0;
/// Width of the soft fade gradient on clipped overflow edges (Winc `TAB_FADE`).
pub(super) const TAB_FADE: f32 = 24.0;
/// Width of the pinned Home icon tab.
pub(super) const HOME_W: f32 = 28.0;
/// Diameter of the circular close button inside a tab (Winc `tab_close`).
pub(super) const CLOSE_SIZE: f32 = 16.0;
/// Extra hit-box margin around the circular close button on every side (Winc `inset(-2, -2)`).
pub(super) const CLOSE_HIT_PAD: f32 = 2.0;
/// Side length of top-bar icon buttons (`+` and `⌄`, Winc `BUTTON`).
pub(super) const BUTTON_SIZE: f32 = 28.0;
/// Gap between the clipped tab strip and the pinned `+` button when overflowing.
pub(super) const OVERFLOW_BTN_GAP: f32 = 6.0;
/// Gap between `+` and `⌄` when overflowing (Winc `TAB_LIST_GAP`).
pub(super) const TAB_LIST_GAP: f32 = 2.0;

/// Horizontal padding and icon/close metrics inside a tool tab (matches Winc `TAB_CHROME`).
pub(super) const TAB_PAD_L: f32 = 10.0;
pub(super) const TAB_ICON_SIZE: f32 = 14.0;
pub(super) const TAB_ICON_GAP: f32 = 7.0;
pub(super) const TAB_CLOSE_GAP: f32 = 6.0;
pub(super) const TAB_PAD_R: f32 = 6.0;
pub(super) const TAB_CHROME: f32 =
    TAB_PAD_L + TAB_ICON_SIZE + TAB_ICON_GAP + TAB_CLOSE_GAP + CLOSE_SIZE + TAB_PAD_R;

/// Slide duration for reorder displacement, drop settle, open grow, and close collapse
/// (Winc `TAB_SLIDE`).
pub(super) const TAB_SLIDE: Duration = Duration::from_millis(150);
/// Content fade-out duration before a closed tab's width collapses (Winc `EXIT_FADE`).
pub(super) const EXIT_FADE: Duration = Duration::from_millis(70);
/// Smooth wheel/reveal scroll glide duration (Winc `SCROLL_GLIDE`).
pub(super) const SCROLL_GLIDE: Duration = Duration::from_millis(125);
/// Fraction of open-grow width after which tab content fades in (Winc `REVEAL_FROM`).
const REVEAL_FROM: f32 = 0.7;

/// Cubic ease-out curve: fast start, calm settle (Winc `animation::ease_out`).
pub(super) fn ease_out(t: f32) -> f32 {
    let r = 1.0 - t.clamp(0.0, 1.0);
    1.0 - r * r * r
}

/// Smoothstep mapping `t` across `start..=end` into `0.0..=1.0` (Winc `animation::stage`).
pub(super) fn smoothstep(t: f32, start: f32, end: f32) -> f32 {
    let x = ((t - start) / (end - start)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Opacity of a newly opening tab's contents at width ratio `share` (Winc `animation::reveal`).
pub(super) fn reveal(share: f32) -> f32 {
    smoothstep(share, REVEAL_FROM, 1.0)
}

/// Frame-clock-driven animation timer backed by `Ui::elapsed()`, so it is deterministic in
/// offscreen tests and idempotent across CPUI's multi-pass frame builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Clock {
    pub(super) start: Duration,
    pub(super) duration: Duration,
}

impl Clock {
    pub(super) fn new(start: Duration, duration: Duration) -> Self {
        Self { start, duration }
    }

    /// Creates a follow-up clock that starts as soon as `self` ends.
    pub(super) fn then(self, duration: Duration) -> Self {
        Self {
            start: self.start + self.duration,
            duration,
        }
    }

    /// Linear progress `0.0..=1.0` at timestamp `now`.
    pub(super) fn linear(self, now: Duration) -> f32 {
        if now <= self.start {
            return 0.0;
        }
        let secs = self.duration.as_secs_f32();
        if secs <= 0.0 {
            return 1.0;
        }
        (now.saturating_sub(self.start).as_secs_f32() / secs).min(1.0)
    }

    /// Cubic ease-out progress `0.0..=1.0` at timestamp `now`.
    pub(super) fn progress(self, now: Duration) -> f32 {
        ease_out(self.linear(now))
    }

    /// Interpolates from `from` to `to` along cubic ease-out.
    pub(super) fn between(self, now: Duration, from: f32, to: f32) -> f32 {
        from + (to - from) * self.progress(now)
    }

    /// Smooth fade-out opacity `1.0 -> 0.0` (Winc `Clock::fade_out`).
    pub(super) fn fade_out(self, now: Duration) -> f32 {
        1.0 - smoothstep(self.linear(now), 0.0, 1.0)
    }

    /// Whether the clock has reached its end at `now`.
    pub(super) fn done(self, now: Duration) -> bool {
        now >= self.start + self.duration
    }
}

/// Horizontal slide animation bringing tab `id` smoothly from `from` px offset back to `0`.
#[derive(Debug, Clone, Copy)]
pub(super) struct TabSlide {
    pub(super) id: TabKey,
    pub(super) from: f32,
    pub(super) clock: Clock,
}

/// A recently closed tab fading out in place before its slot collapses (Winc `TabGhost`).
#[derive(Debug, Clone, Copy)]
pub(super) struct TabGhost {
    pub(super) id: TabKey,
    pub(super) left: f32,
    pub(super) width: f32,
    pub(super) active: bool,
    pub(super) fade: Clock,
    pub(super) clock: Clock,
}

/// Smooth horizontal scroll glide for notched wheel ticks and active-tab reveal.
#[derive(Debug, Clone, Copy)]
pub(super) struct ScrollGlide {
    pub(super) from: f32,
    pub(super) to: f32,
    pub(super) clock: Clock,
}

impl ScrollGlide {
    pub(super) fn value(self, now: Duration) -> f32 {
        self.clock.between(now, self.from, self.to)
    }

    pub(super) fn done(self, now: Duration) -> bool {
        self.clock.done(now)
    }

    /// Extends an active glide in the same direction without restarting velocity from zero,
    /// mirroring Winc's `WheelGlide::extend`.
    pub(super) fn extend(&mut self, now: Duration, delta: f32, max_scroll: f32) -> bool {
        let current = self.value(now);
        let remaining = self.to - current;
        if remaining * delta <= 0.0 {
            return false;
        }
        let ran = now.saturating_sub(self.clock.start).min(SCROLL_GLIDE);
        self.from = current;
        self.to = (self.to + delta).clamp(0.0, max_scroll);
        self.clock = Clock::new(now, SCROLL_GLIDE + ran);
        true
    }
}

/// Maximum width of a single tool tab for the given strip width `total_room`: lets complete tool
/// names display without premature ellipsis while still capping any oversized tab to the strip's
/// visible viewport (Winc `tab_width_limit` with `fullTabNames` enabled).
pub(super) fn tab_width_limit(total_room: f32) -> f32 {
    let view = total_room - OVERFLOW_BTN_GAP - 2.0 * BUTTON_SIZE - TAB_LIST_GAP;
    view.floor().max(TAB_MAX_W)
}

/// Computes `(tab_width, elided)` from measured label width `text_w`, upper bound `widest`, and
/// optional rapid-close `locked` width (Winc `tab_label_width`).
pub(super) fn measure_tab_width(text_w: f32, widest: f32, locked: Option<f32>) -> (f32, bool) {
    if let Some(width) = locked {
        let elided = text_w > (width - TAB_CHROME) + 0.5;
        return (width, elided);
    }
    let full = (f64::from(TAB_CHROME) + f64::from(text_w)).ceil();
    let width = full.clamp(f64::from(TAB_MIN_W), f64::from(widest)) as f32;
    let elided = text_w > (width - TAB_CHROME) + 0.5;
    (width, elided)
}

/// Computes `(old_index, slide_from)` for tabs to the right of a closed tab at `index`
/// (exact Winc `close_shifts`).
///
/// `lock` overrides the width of the tab sliding into the vacated slot so consecutive mouse clicks
/// on the close button stay aligned under the cursor.
pub(super) fn close_shifts(
    widths: &[f32],
    index: usize,
    lock: Option<(usize, f32)>,
) -> Vec<(usize, f32)> {
    if index >= widths.len() {
        return Vec::new();
    }
    let slot = |w: &[f32], i: usize| -> f32 { w[..i].iter().map(|v| v + TAB_GAP).sum() };
    let mut after = widths.to_vec();
    after.remove(index);
    if let Some((locked, width)) = lock
        && let Some(slot_w) = after.get_mut(locked)
    {
        *slot_w = width;
    }
    (index + 1..widths.len())
        .map(|old| (old, slot(widths, old) - slot(&after, old - 1)))
        .filter(|(_, from)| from.abs() > 0.5)
        .collect()
}

/// Snaps a logical scroll offset to the nearest physical pixel to keep glyph rasterization crisp.
pub(super) fn snap_scroll(scroll: f32, scale: f32) -> f32 {
    let scale = scale.max(1.0);
    (scroll * scale).round() / scale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_cubic_ease_out_and_chained_sequence() {
        let t0 = Duration::from_millis(100);
        let fade = Clock::new(t0, EXIT_FADE);
        let slide = fade.then(TAB_SLIDE);

        assert_eq!(fade.fade_out(t0), 1.0);
        assert_eq!(slide.progress(t0), 0.0);
        assert_eq!(slide.progress(t0 + EXIT_FADE), 0.0);
        assert_eq!(fade.fade_out(t0 + EXIT_FADE), 0.0);
        assert!(fade.done(t0 + EXIT_FADE));
        assert!(!slide.done(t0 + EXIT_FADE));

        let mid = t0 + EXIT_FADE + TAB_SLIDE / 2;
        let p = slide.progress(mid);
        // Cubic ease-out at t=0.5 is 1 - 0.5^3 = 0.875.
        assert!((p - 0.875).abs() < 1e-4, "progress {p}");
        assert!(slide.done(t0 + EXIT_FADE + TAB_SLIDE));
    }

    #[test]
    fn reveal_stays_hidden_until_seventy_percent() {
        assert_eq!(reveal(0.0), 0.0);
        assert_eq!(reveal(0.69), 0.0);
        assert!(reveal(0.85) > 0.4 && reveal(0.85) < 0.6);
        assert_eq!(reveal(1.0), 1.0);
    }

    #[test]
    fn close_shifts_respects_width_lock() {
        let widths = [140.0, 96.0, 120.0];
        // Without lock: tab 1 shifts left by 144, tab 2 shifts left by 144.
        let unlocked = close_shifts(&widths, 0, None);
        assert_eq!(unlocked, vec![(1, 144.0), (2, 144.0)]);

        // With lock on slot 0 to 140.0: tab 1 shifts by 144 to slot 0 (with locked width 140),
        // while tab 2 shifts by 100 (96 + 4) to slot 1 at x=144.
        let locked = close_shifts(&widths, 0, Some((0, 140.0)));
        assert_eq!(locked, vec![(1, 144.0), (2, 100.0)]);
    }

    #[test]
    fn scroll_glide_extends_in_same_direction_only() {
        let t0 = Duration::from_millis(0);
        let mut glide = ScrollGlide {
            from: 0.0,
            to: 100.0,
            clock: Clock::new(t0, SCROLL_GLIDE),
        };
        let t1 = Duration::from_millis(50);
        assert!(glide.extend(t1, 100.0, 400.0));
        assert_eq!(glide.to, 200.0);
        assert_eq!(
            glide.clock.duration,
            SCROLL_GLIDE + Duration::from_millis(50)
        );
        // Opposite direction returns false so caller starts a fresh glide.
        assert!(!glide.extend(t1 + Duration::from_millis(10), -50.0, 400.0));
    }

    #[test]
    fn measure_tab_width_clamps_and_detects_elision() {
        let (narrow, elided) = measure_tab_width(10.0, 300.0, None);
        assert_eq!(narrow, TAB_MIN_W);
        assert!(!elided);

        let (fit, elided) = measure_tab_width(120.0, 300.0, None);
        assert_eq!(fit, (TAB_CHROME + 120.0).ceil());
        assert!(!elided);

        let (capped, elided) = measure_tab_width(400.0, 200.0, None);
        assert_eq!(capped, 200.0);
        assert!(elided);
    }
}
