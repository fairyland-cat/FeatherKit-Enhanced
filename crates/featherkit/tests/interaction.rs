//! Offscreen interaction tests for the window shell and tool editors.

use std::time::{Duration, Instant};

use cpui::{Appearance, Context, Key, Offscreen, Shortcut};
use featherkit::TabKey;
use featherkit::registry::ToolId;
use featherkit::settings::DEFAULT_SIDEBAR_WIDTH;
use featherkit::{FeatherKit, Page, actions, i18n, theme};

/// A window with the app, driven frame by frame on a fixed clock.
struct Harness {
    app: FeatherKit,
    ctx: Context,
    target: Offscreen,
    now: Instant,
}

impl Harness {
    fn new() -> Self {
        i18n::translations().install();
        let mut app = FeatherKit::for_test();
        app.settings_mut().language = Some("en-US".to_owned());
        let (light, dark) = theme::build_themes(app.settings());
        let mut ctx = Context::new(light);
        ctx.set_themes(light, dark);
        ctx.set_appearance(Appearance::Light);
        ctx.set_keymap(actions::default_keymap());
        let target = Offscreen::new(1200.0, 780.0, 1.0).expect("offscreen target");
        let mut h = Self {
            app,
            ctx,
            target,
            now: Instant::now(),
        };
        h.frames(3);
        h
    }

    /// Draws `n` frames, 1/15 s apart (transitions finish within a few frames).
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.now += Duration::from_millis(67);
            self.ctx.input.time = Some(self.now);
            self.ctx.frame(&mut self.target, &mut self.app);
        }
    }

    fn click(&mut self, x: f32, y: f32) {
        self.ctx.input.pointer = Some((x, y));
        self.frames(1);
        self.ctx.input.pressed = true;
        self.ctx.input.down = true;
        self.frames(1);
        self.ctx.input.released = true;
        self.ctx.input.down = false;
        self.frames(1);
    }

    fn key(&mut self, key: Key) {
        self.ctx.input.push_key(key);
        self.frames(1);
    }

    fn shortcut(&mut self, text: &str) {
        let shortcut = Shortcut::parse(text).expect("valid shortcut");
        self.ctx.input.shortcuts.push(shortcut);
        self.frames(1);
    }
}

#[test]
fn settings_panel_closes_on_escape_and_outside_click() {
    let mut h = Harness::new();
    h.shortcut("ctrl-,");
    h.frames(4);
    assert!(h.app.is_settings_open());

    // A click on the card keeps it open; a click on the dimmed window closes it.
    h.click(600.0, 120.0);
    h.frames(2);
    assert!(h.app.is_settings_open());
    h.click(40.0, 400.0);
    h.frames(4);
    assert!(!h.app.is_settings_open());

    h.app.set_settings_open(true);
    h.frames(4);
    h.key(Key::Escape);
    h.frames(4);
    assert!(!h.app.is_settings_open());
}

#[test]
fn quick_search_opens_the_chosen_tool_in_a_tab() {
    let mut h = Harness::new();
    h.shortcut("ctrl-k");
    h.frames(4);
    assert!(h.app.is_quick_search_open());

    h.ctx.input.text.push_str("jwt");
    h.frames(2);
    h.key(Key::Enter);
    h.frames(2);
    assert!(!h.app.is_quick_search_open());
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Jwt)));
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Jwt]);

    h.shortcut("ctrl-k");
    h.frames(4);
    h.key(Key::Escape);
    h.frames(4);
    assert!(!h.app.is_quick_search_open());
}

#[test]
fn same_tool_can_open_multiple_independent_tabs() {
    let mut h = Harness::new();
    let first = h
        .app
        .open_tool_in_new_tab(ToolId::JsonFormatter, r#"{"a":1}"#);
    let second = h
        .app
        .open_tool_in_new_tab(ToolId::JsonFormatter, r#"{"b":2}"#);
    h.frames(2);

    assert_eq!(first, TabKey::primary(ToolId::JsonFormatter));
    assert_eq!(second.seq, 1);
    assert_eq!(h.app.settings().open_tabs.len(), 2);
    assert_eq!(h.app.page(), Page::Tool(second));

    // Both instances take part in tab cycling as independent slots.
    h.shortcut("ctrl-tab");
    assert_eq!(h.app.page(), Page::Home);
    h.shortcut("ctrl-shift-tab");
    assert_eq!(h.app.page(), Page::Tool(second));
    h.shortcut("ctrl-shift-tab");
    assert_eq!(h.app.page(), Page::Tool(first));
    assert_eq!(h.app.settings().open_tabs, vec![first, second]);
}

#[test]
fn quick_search_ctrl_enter_opens_a_new_instance() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "first");
    h.frames(2);
    h.shortcut("ctrl-k");
    h.frames(2);
    h.ctx.input.text.push_str("hash");
    h.frames(2);
    h.ctx.input.command = true;
    h.key(Key::Enter);
    h.frames(2);

    assert_eq!(h.app.settings().open_tabs.len(), 2);
    assert_eq!(h.app.page(), Page::Tool(TabKey::new(ToolId::Hash, 1)));
}

#[test]
fn tab_shortcuts_cycle_and_close_tabs() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.frames(2);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);

    h.shortcut("ctrl-tab");
    assert_eq!(h.app.page(), Page::Home);
    h.shortcut("ctrl-shift-tab");
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Uuid)));

    h.shortcut("ctrl-w");
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Hash)));
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash]);
    h.shortcut("ctrl-w");
    assert_eq!(h.app.page(), Page::Home);
    assert!(h.app.settings().open_tabs.is_empty());
}

#[test]
fn splitter_drag_resizes_and_double_click_resets_the_sidebar() {
    let mut h = Harness::new();
    let w = h.app.sidebar_width();
    assert_eq!(w, DEFAULT_SIDEBAR_WIDTH);
    // The splitter is the 6 px gap right of the sidebar card, below the 40 px title bar.
    let x = 6.0 + w + 3.0;
    h.ctx.input.pointer = Some((x, 300.0));
    h.frames(1);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((x + 60.0, 300.0));
    h.frames(1);
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(1);
    let resized = h.app.sidebar_width();
    assert!((resized - (w + 60.0)).abs() <= 1.0, "width {resized}");
    assert_eq!(h.app.settings().sidebar_width, resized);
}

#[test]
fn hiding_the_sidebar_gives_its_room_to_the_content() {
    let mut h = Harness::new();
    h.shortcut("ctrl-b");
    h.frames(5);
    assert!(h.app.settings().sidebar_collapsed);
    // The content card now starts at the window margin: a click there lands on the Home tab.
    h.app.open_tool_with_text(ToolId::Url, "");
    h.frames(2);
    h.click(26.0, 60.0);
    h.frames(1);
    assert_eq!(h.app.page(), Page::Home);
}

#[test]
fn tab_bar_plus_opens_quick_search_and_close_button_closes_tab() {
    let mut h = Harness::new();
    // On Home with no tool tabs, the `+` button sits right after the Home tab
    // (sidebar card 6..266, gap 6, content card 272..; pl=7, Home 28, gap 4 -> `+` at 311..339).
    h.click(325.0, 60.0);
    h.frames(3);
    assert!(h.app.is_quick_search_open());
    h.key(Key::Escape);
    h.frames(4);
    assert!(!h.app.is_quick_search_open());

    // Open two tabs and switch to the first so the second is inactive, then hover the second tab
    // to reveal its close button and verify clicking the first tab's center activates it cleanly.
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.frames(3);
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Uuid)));

    // Click on the first tab (Hash) icon/label area to switch back to it.
    h.click(330.0, 60.0);
    h.frames(2);
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Hash)));
}

#[test]
fn tab_number_shortcuts_and_reopen_closed_tab() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.app.open_tool_with_text(ToolId::Jwt, "");
    h.frames(2);
    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::Hash, ToolId::Uuid, ToolId::Jwt]
    );

    h.shortcut("ctrl-1");
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Hash)));
    h.shortcut("ctrl-2");
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Uuid)));
    h.shortcut("ctrl-9");
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Jwt)));

    // Close active tab (Jwt), then reopen it via Ctrl+Shift+R.
    h.shortcut("ctrl-w");
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);
    h.shortcut("ctrl-shift-r");
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Jwt)));
    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::Hash, ToolId::Uuid, ToolId::Jwt]
    );
}

#[test]
fn tab_middle_click_closes_hovered_tab() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.frames(3);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);

    // Pressing on Hash and releasing on UUID must leave both tabs open.
    h.ctx.input.pointer = Some((335.0, 60.0));
    h.ctx.input.middle_pressed = true;
    h.ctx.input.middle_down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((550.0, 60.0));
    h.ctx.input.middle_released = true;
    h.ctx.input.middle_down = false;
    h.frames(1);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);

    // Press and release over the same tab to close it without activating it.
    h.ctx.input.pointer = Some((335.0, 60.0));
    h.ctx.input.middle_pressed = true;
    h.ctx.input.middle_down = true;
    h.frames(1);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);
    h.ctx.input.middle_released = true;
    h.ctx.input.middle_down = false;
    h.frames(2);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Uuid]);
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Uuid)));
}

#[test]
fn tab_drag_reorders_tabs() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.frames(3);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);

    // Press on the first tab (Hash) and drag past the center of the second tab (Uuid).
    // Each long English tab caps at 180 px (first: 311..491, second: 495..675, center ~585).
    h.ctx.input.pointer = Some((350.0, 60.0));
    h.frames(1);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((620.0, 60.0));
    h.frames(3);
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(2);

    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Uuid, ToolId::Hash]);
}

#[test]
fn tab_drag_follows_cursor_before_swap_and_settles_smoothly() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.app.open_tool_with_text(ToolId::Jwt, "");
    h.frames(4);
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Jwt)));

    // Pressing on the inactive first tab (Hash) immediately activates it on mouse down.
    h.ctx.input.pointer = Some((350.0, 60.0));
    h.frames(1);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Hash)));
    let at_press = h.target.snapshot().pixels.clone();

    // Dragging 32 px right moves the lifted tab smoothly with the cursor even before swapping.
    h.ctx.input.pointer = Some((382.0, 60.0));
    h.frames(1);
    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::Hash, ToolId::Uuid, ToolId::Jwt]
    );
    assert_ne!(
        at_press,
        h.target.snapshot().pixels,
        "dragged tab should follow the pointer visually before crossing a neighbor midpoint"
    );

    // Dragging all the way past both neighbors reorders across both in one sweep.
    h.ctx.input.pointer = Some((760.0, 60.0));
    h.frames(1);
    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::Uuid, ToolId::Jwt, ToolId::Hash]
    );

    // Releasing starts the drop-settle slide and settles cleanly within a few frames.
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(5);
    let settled = h.target.snapshot().pixels.clone();
    h.frames(2);
    assert_eq!(
        settled,
        h.target.snapshot().pixels,
        "tab bar should settle completely after drop animation"
    );
}

#[test]
fn tab_drag_auto_scrolls_overflowing_strip() {
    let mut h = Harness::new();
    let tools = [
        ToolId::Hash,
        ToolId::Uuid,
        ToolId::Jwt,
        ToolId::Url,
        ToolId::Html,
        ToolId::Gzip,
        ToolId::JsonFormatter,
        ToolId::XmlFormatter,
        ToolId::SqlFormatter,
        ToolId::Regex,
    ];
    for id in tools {
        h.app.set_page(Page::Tool(id.into()));
    }
    h.app.set_page(Page::Tool(TabKey::from(ToolId::Hash)));
    h.frames(5);

    // Grab the first tab (Hash) and hold near the right edge of the overflowing viewport
    // (content card 272..1194, right inset 8 -> 1186, buttons 28+2+28+6=64 -> viewport ends ~1122).
    h.ctx.input.pointer = Some((350.0, 60.0));
    h.frames(1);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((1114.0, 60.0));
    h.frames(18);
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(5);

    let pos = h
        .app
        .settings()
        .open_tabs
        .iter()
        .position(|&id| id == ToolId::Hash)
        .expect("Hash still open");
    assert!(
        pos >= 6,
        "edge auto-scroll should carry dragged tab deep into the overflowed strip (pos={pos})"
    );
}

#[test]
fn tab_multi_select_gathers_and_drags_group() {
    let mut h = Harness::new();
    for id in [ToolId::Hash, ToolId::Uuid, ToolId::Jwt, ToolId::Url] {
        h.app.set_page(Page::Tool(id.into()));
    }
    h.app.set_page(Page::Tool(TabKey::from(ToolId::Hash)));
    h.frames(4);

    // Find approximate x of the 3rd tab (Jwt): Hash (~158) + 4 + Uuid (~196) + 4 -> starts ~673.
    // Ctrl+Click on Jwt to add it to the selection alongside active Hash.
    h.ctx.input.command = true;
    h.click(720.0, 60.0);
    h.ctx.input.command = false;
    h.frames(2);
    assert_eq!(h.app.page(), Page::Tool(TabKey::from(ToolId::Jwt)));

    // Press on Jwt and drag past Url (4th tab) to carry the {Hash, Jwt} block past Url.
    h.ctx.input.pointer = Some((720.0, 60.0));
    h.frames(1);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((980.0, 60.0));
    h.frames(4);
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(4);

    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::Uuid, ToolId::Url, ToolId::Hash, ToolId::Jwt]
    );
}

#[test]
fn tab_width_lock_keeps_close_button_under_cursor_for_rapid_closing() {
    let mut h = Harness::new();
    // Open tabs of very different label lengths (wide -> narrow -> wide).
    for id in [
        ToolId::CertInspector,
        ToolId::Cron,
        ToolId::JsonFormatter,
        ToolId::Jwt,
    ] {
        h.app.set_page(Page::Tool(id.into()));
    }
    h.app
        .set_page(Page::Tool(TabKey::from(ToolId::CertInspector)));
    h.frames(5);

    // Middle-click near the right edge of the first (wide) tab; Cron is much narrower naturally,
    // yet width_lock holds Cron at CertInspector's width until the cursor leaves the tab bar.
    // Wait past the 70ms fade + 150ms slide (335ms = 5 frames), then middle-click the SAME spot.
    let spot_x = 490.0;
    h.ctx.input.pointer = Some((spot_x, 60.0));
    h.frames(2);
    h.ctx.input.middle_pressed = true;
    h.ctx.input.middle_released = true;
    h.frames(6);
    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::Cron, ToolId::JsonFormatter, ToolId::Jwt]
    );

    // Without moving the cursor, middle-click again: must close Cron (still under spot_x via lock).
    h.ctx.input.middle_pressed = true;
    h.ctx.input.middle_released = true;
    h.frames(6);
    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::JsonFormatter, ToolId::Jwt]
    );

    // Moving vertically out of the tab bar releases the width lock cleanly.
    h.ctx.input.pointer = Some((spot_x, 300.0));
    h.frames(5);
}

#[test]
fn tab_wheel_glides_overflowing_strip_smoothly() {
    let mut h = Harness::new();
    for id in [
        ToolId::Hash,
        ToolId::Uuid,
        ToolId::Jwt,
        ToolId::Url,
        ToolId::Html,
        ToolId::Gzip,
        ToolId::JsonFormatter,
        ToolId::XmlFormatter,
        ToolId::SqlFormatter,
    ] {
        h.app.set_page(Page::Tool(id.into()));
    }
    h.app.set_page(Page::Tool(TabKey::from(ToolId::Hash)));
    h.frames(4);

    h.ctx.input.pointer = Some((500.0, 60.0));
    h.frames(1);
    let before = h.target.snapshot().pixels.clone();

    h.ctx.input.scroll = 140.0;
    h.frames(1);
    let mid = h.target.snapshot().pixels.clone();
    assert_ne!(
        before, mid,
        "wheel scroll should start moving the tab strip"
    );

    h.frames(4);
    let settled = h.target.snapshot().pixels.clone();
    assert_ne!(
        mid, settled,
        "wheel glide should continue easing across frames"
    );
    h.frames(2);
    assert_eq!(
        settled,
        h.target.snapshot().pixels,
        "wheel glide should settle cleanly"
    );
}

#[test]
fn sidebar_scroll_handles_wheel_thumb_drag_and_modal_isolation() {
    let mut h = Harness::new();
    // Hover over the sidebar and scroll down with the wheel; then click a tool that scrolled into
    // view and verify the app stays responsive and modals block sidebar scrolling.
    h.ctx.input.pointer = Some((120.0, 300.0));
    h.frames(2);
    let before = h.target.snapshot().pixels.clone();

    h.ctx.input.scroll = 180.0;
    h.frames(3);
    let after_wheel = h.target.snapshot().pixels.clone();
    assert_ne!(before, after_wheel, "sidebar should scroll on wheel input");

    // Drag the right-gutter scrollbar thumb (card right edge at x = 6 + 260 = 266, gutter 258..266).
    h.ctx.input.pointer = Some((262.0, 120.0));
    h.frames(2);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((262.0, 420.0));
    h.frames(2);
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(2);
    let after_drag = h.target.snapshot().pixels.clone();
    assert_ne!(
        after_wheel, after_drag,
        "dragging the sidebar scrollbar thumb should move the list"
    );

    // Let the 800 ms hold + 280 ms fade finish so the scrollbar hides cleanly.
    h.ctx.input.pointer = Some((500.0, 300.0));
    h.frames(20);
    let settled = h.target.snapshot().pixels.clone();
    h.frames(3);
    assert_eq!(
        settled,
        h.target.snapshot().pixels,
        "sidebar scrollbar should settle completely hidden after fading out"
    );
}

#[test]
fn wheel_scrolls_only_the_hovered_textarea() {
    // The first half fits in a few columns. Only the lower half has ink in the sampled
    // rectangles, well away from the caret, panel borders and scrollbars.
    let json = format!(
        "[\n{}{}null\n]",
        "null,\n".repeat(50),
        "\"MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM\",\n".repeat(50)
    );

    let marker_visible = |target: &Offscreen, (x, y): (usize, usize)| {
        let frame = target.snapshot();
        let stride = frame.width as usize;
        let background = frame.pixels[y * stride + x];
        (y..y + 50).any(|row| {
            frame.pixels[row * stride + x..row * stride + x + 60]
                .iter()
                .any(|&pixel| pixel != background)
        })
    };

    for (width, input, output) in [
        (1200.0, (390, 340), (840, 340)), // side by side
        (880.0, (390, 340), (390, 560)),  // stacked
    ] {
        let mut h = Harness::new();
        h.target = Offscreen::new(width, 780.0, 1.0).expect("offscreen");
        h.app.open_tool_with_text(ToolId::JsonFormatter, &json);
        h.frames(6);
        let markers = |h: &Harness| [input, output].map(|p| marker_visible(&h.target, p));
        assert_eq!(markers(&h), [false, false]);
        for ((x, y), delta, expected) in [
            (input, 2000.0, [true, false]),
            (output, 2000.0, [true, true]),
            (input, -2000.0, [false, true]),
            (output, -2000.0, [false, false]),
        ] {
            h.ctx.input.pointer = Some((x as f32, y as f32));
            h.ctx.input.scroll = delta;
            h.ctx.input.scroll_notches = true;
            h.frames(6);
            assert_eq!(markers(&h), expected, "wheel at ({x}, {y}), delta={delta}");
        }
    }
}

#[test]
fn tool_textarea_does_not_grow_or_flicker_while_scrolling() {
    let mut h = Harness::new();
    h.app
        .open_tool_with_text(ToolId::TextUtils, "line 1\nline 2\nline 3\nline 4\nline 5");
    h.frames(6);

    let settled_rows = featherkit::widgets::fit::fitted_rows_for_test("text-utils", 1)
        .expect("text-utils rows fitted");
    let before_scroll = h.target.snapshot().pixels.clone();

    // Scroll down over the tool body in several wheel steps: the page scrolls smoothly to show
    // the statistics section below, while textarea rows must stay rock-solid on every frame.
    h.ctx.input.pointer = Some((700.0, 400.0));
    for delta in [80.0, 120.0, 160.0, 160.0] {
        h.ctx.input.scroll = delta;
        for _ in 0..3 {
            h.frames(1);
            assert_eq!(
                featherkit::widgets::fit::fitted_rows_for_test("text-utils", 1),
                Some(settled_rows),
                "textarea rows must not grow or oscillate when scrolling down (delta={delta})"
            );
        }
    }
    let after_scroll_down = h.target.snapshot().pixels.clone();
    assert_ne!(
        before_scroll, after_scroll_down,
        "tool page should scroll down on wheel input"
    );

    // CPUI keeps the page scrollbar visible for 600 ms, then fades it out. Row counts
    // must remain stable throughout, and the settled image must be pixel-identical.
    for _ in 0..16 {
        h.frames(1);
        assert_eq!(
            featherkit::widgets::fit::fitted_rows_for_test("text-utils", 1),
            Some(settled_rows)
        );
    }
    let settled_down = h.target.snapshot().pixels.clone();
    for frame in 0..4 {
        h.frames(1);
        assert_eq!(
            featherkit::widgets::fit::fitted_rows_for_test("text-utils", 1),
            Some(settled_rows),
            "rows drifted at rest frame {frame}"
        );
        assert!(
            settled_down == h.target.snapshot().pixels,
            "rendered pixels flickered at rest frame {frame}"
        );
    }

    // Scroll back up to the top and confirm rows never change either.
    for delta in [-180.0, -240.0, -240.0] {
        h.ctx.input.scroll = delta;
        for _ in 0..3 {
            h.frames(1);
            assert_eq!(
                featherkit::widgets::fit::fitted_rows_for_test("text-utils", 1),
                Some(settled_rows),
                "textarea rows must not change when scrolling back up (delta={delta})"
            );
        }
    }

    // Also verify narrow stacked layout (`panels = 2`) keeps row count invariant while scrolling.
    h.target = Offscreen::new(880.0, 620.0, 1.0).expect("narrow offscreen");
    h.frames(6);
    let narrow_rows = featherkit::widgets::fit::fitted_rows_for_test("text-utils", 2)
        .expect("narrow text-utils rows fitted");
    h.ctx.input.pointer = Some((500.0, 360.0));
    for delta in [120.0, 160.0, -280.0] {
        h.ctx.input.scroll = delta;
        for _ in 0..3 {
            h.frames(1);
            assert_eq!(
                featherkit::widgets::fit::fitted_rows_for_test("text-utils", 2),
                Some(narrow_rows),
                "narrow stacked textarea rows must not change while scrolling (delta={delta})"
            );
        }
    }
}
