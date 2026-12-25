//! Top-level FeatherKit `cpui::App` implementation.
//!
//! The window follows Winc's island layout: the frame color fills the window, the title bar and
//! the status bar sit on it, and the sidebar and the content area are two rounded cards floating
//! between them. Settings and Quick Search open as modal cards over the window.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use cpui::{App, Appearance, CursorIcon, FileDialog, IconName, Place, Ui, t};

use crate::actions::Command;
use crate::registry::{ToolId, meta};
use crate::settings::{DEFAULT_SIDEBAR_WIDTH, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, Settings};
use crate::shell::{
    dialogs, header, home, settings_page, sidebar, status_bar, tabs, titlebar, update_dialog,
    welcome, window_chrome,
};
use crate::theme::{self, ISLAND_GAP, RADIUS_CARD};
use crate::tools::{self, SettingsAction, Tool, ToolCx};
use crate::updater::{self, ApplyOutcome, UpdateEvent, UpdateManager};
use crate::widgets;

/// Padding and section gap of the scrollable tool body.
const BODY_PAD_X: f32 = 24.0;
const BODY_PAD_TOP: f32 = 8.0;
const BODY_PAD_BOTTOM: f32 = 20.0;
const BODY_GAP: f32 = 18.0;

/// Minimum dwell time before a casually browsed sidebar tool is recorded into Recent Tools.
const RECENT_DWELL: Duration = Duration::from_secs(3);

/// File dialog key of the start page's "Open File…".
const OPEN_FILE_DIALOG: (&str, &str) = ("home", "open-file");
/// Maximum number of recently closed tabs remembered for reopen.
const MAX_CLOSED_TABS: usize = 12;

/// Active navigation destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    Tool(TabKey),
}

/// Identifies one independent instance of a tool.
///
/// `seq == 0` is the primary instance and keeps the legacy storage form (`"jwt"`). Additional
/// instances use `"jwt#2"`, `"jwt#3"`, … in `settings.toml`, so old configurations migrate
/// without a conversion step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TabKey {
    pub tool: ToolId,
    pub seq: u32,
}

impl TabKey {
    /// Creates a tab instance key. `seq` is zero-based.
    pub const fn new(tool: ToolId, seq: u32) -> Self {
        Self { tool, seq }
    }

    /// Creates the primary (first) instance key of `tool`.
    pub const fn primary(tool: ToolId) -> Self {
        Self { tool, seq: 0 }
    }

    /// Stable key used in `settings.toml`.
    pub fn storage_key(self) -> String {
        if self.seq == 0 {
            self.tool.key().to_owned()
        } else {
            format!("{}#{}", self.tool.key(), self.seq + 1)
        }
    }

    /// Parses a persisted key, accepting both the legacy form and the `#n` instance suffix.
    pub fn from_storage_key(key: &str) -> Option<Self> {
        if let Some((tool_key, ordinal)) = key.rsplit_once('#') {
            let seq = ordinal.parse::<u32>().ok()?.checked_sub(1)?;
            return Some(Self::new(ToolId::from_key(tool_key)?, seq));
        }
        Some(Self::primary(ToolId::from_key(key)?))
    }

    /// One-based ordinal shown in the tab label when several instances of a tool are open.
    pub const fn ordinal(self) -> u32 {
        self.seq + 1
    }
}

impl From<ToolId> for TabKey {
    fn from(tool: ToolId) -> Self {
        Self::primary(tool)
    }
}

/// Convenience for comparing a tab instance with the tool it hosts (older call sites and tests
/// only care about the tool). Tab-to-tab comparisons remain exact through the derived impl.
impl PartialEq<ToolId> for TabKey {
    fn eq(&self, other: &ToolId) -> bool {
        self.tool == *other
    }
}

/// Root FeatherKit application state.
pub struct FeatherKit {
    settings: Settings,
    settings_path: Option<PathBuf>,
    settings_dirty: bool,
    headless: bool,
    page: Page,
    tools: HashMap<TabKey, Box<dyn Tool>>,
    quick_search: dialogs::QuickSearchState,
    settings_open: bool,
    settings_view: settings_page::SettingsView,
    sidebar_w: f32,
    detect: home::DetectState,
    pending_nav: Option<(ToolId, String)>,
    pending_nav_new: Option<(ToolId, String)>,
    pending_settings_action: Option<SettingsAction>,
    pending_recent: Option<(ToolId, Instant)>,
    closed_tabs: Vec<TabKey>,
    tool_body_h: f32,
    /// Cached measured width of the tool body content pane, used to size adaptive tool layouts.
    tool_content_w: f32,
    updater: UpdateManager,
    first_frame: bool,
}

impl Default for FeatherKit {
    fn default() -> Self {
        Self::new()
    }
}

impl FeatherKit {
    /// Creates the production application by loading persisted settings from disk.
    pub fn new() -> Self {
        let (settings, settings_path) = Settings::load_default();
        let initial_page = settings.last_page.map_or(Page::Home, Page::Tool);
        Self::with_settings(settings, settings_path, false, initial_page)
    }

    /// Creates an in-memory instance for automated offscreen tests (no disk I/O or OS hooks).
    pub fn for_test() -> Self {
        Self::with_settings(Settings::for_test(), None, true, Page::Home)
    }

    fn with_settings(
        settings: Settings,
        settings_path: Option<PathBuf>,
        headless: bool,
        page: Page,
    ) -> Self {
        let sidebar_w = settings.sidebar_width;
        Self {
            settings,
            settings_path,
            settings_dirty: false,
            headless,
            page,
            tools: HashMap::new(),
            quick_search: dialogs::QuickSearchState::default(),
            settings_open: false,
            settings_view: settings_page::SettingsView::default(),
            sidebar_w,
            detect: home::DetectState::default(),
            pending_nav: None,
            pending_nav_new: None,
            pending_settings_action: None,
            pending_recent: None,
            closed_tabs: Vec::new(),
            tool_body_h: 0.0,
            tool_content_w: 0.0,
            updater: UpdateManager::default(),
            first_frame: true,
        }
    }

    /// Returns a reference to the current settings (useful for initial window setup).
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Returns a mutable reference to settings (used by automated tests).
    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    /// Injects an updater state directly (used by automated offscreen UI tests).
    #[doc(hidden)]
    pub fn set_update_state_for_test(&mut self, state: updater::UpdateState) {
        self.updater.set_state_for_test(state);
    }

    /// Opens a tool in its existing tab (or the primary tab) and passes sample text into it.
    pub fn open_tool_with_text(&mut self, id: ToolId, text: &str) {
        self.open_tool(id, Some(text));
    }

    /// Opens a fresh independent instance of `id` in a new tab (used by tests and callers that
    /// need parallel tool state, e.g. multiple QR decode results).
    pub fn open_tool_in_new_tab(&mut self, id: ToolId, text: &str) -> TabKey {
        self.open_tool_instance(id, Some(text))
    }

    /// Switches the active page programmatically (used by tests and navigation).
    pub fn set_page(&mut self, page: Page) {
        self.page = page;
        self.pending_recent = None;
        match page {
            Page::Tool(key) => {
                self.settings.push_recent(key.tool);
                self.settings.open_tab_key(key);
                self.settings.last_page = Some(key);
            }
            Page::Home => self.settings.last_page = None,
        }
        self.settings_dirty = true;
    }

    /// Shows or hides the Settings panel (used by tests and shortcuts).
    pub fn set_settings_open(&mut self, open: bool) {
        self.settings_open = open;
    }

    /// Selects a page of the Settings panel by index (used by screenshot tests).
    #[doc(hidden)]
    pub fn set_settings_section_for_test(&mut self, index: usize) {
        self.settings_view.section = settings_page::Section::from_index(index);
    }

    /// Opens the Quick Search palette (used by tests and shortcuts).
    pub fn open_quick_search(&mut self) {
        self.quick_search.open();
    }

    /// Returns the current page.
    pub fn page(&self) -> Page {
        self.page
    }

    /// Whether the Settings panel is open.
    pub fn is_settings_open(&self) -> bool {
        self.settings_open
    }

    /// Whether the Quick Search palette is open.
    pub fn is_quick_search_open(&self) -> bool {
        self.quick_search.open
    }

    /// Sidebar width in logical pixels.
    pub fn sidebar_width(&self) -> f32 {
        self.sidebar_w
    }

    /// Injects a clipboard detection payload directly (used in tests and manual checks).
    pub fn detect_text(&mut self, text: &str) -> bool {
        let hits = featherkit_core::detect::detect(text);
        let suggestions: Vec<ToolId> = hits
            .into_iter()
            .filter_map(|(key, _)| ToolId::from_key(key))
            .collect();
        let found = !suggestions.is_empty();
        self.detect = home::DetectState::new(if found { text } else { "" }, suggestions);
        found
    }

    fn run_clipboard_detection(&mut self, ui: &mut Ui<'_>, show_empty_toast: bool) {
        let found = ui
            .clipboard_text()
            .is_some_and(|clip| self.detect_text(&clip));
        if !found && show_empty_toast {
            ui.toast(t!("app-detect-none"));
        }
    }

    fn apply_startup(&mut self, ui: &mut Ui<'_>) {
        self.first_frame = false;
        let lang = self
            .settings
            .language
            .as_deref()
            .unwrap_or_else(|| settings_page::resolve_system_language());
        ui.set_language(lang);
        let (light, dark) = theme::build_themes(&self.settings);
        ui.set_themes(light, dark);
        ui.set_appearance(Appearance::from(self.settings.appearance));
        if self.settings.always_on_top {
            ui.set_always_on_top(true);
        }
        if !self.headless {
            window_chrome::set_borderless(ui, !self.settings.use_system_titlebar);
            updater::cleanup_old_binary();
            if self.settings.check_updates_on_startup {
                self.updater.start_check(ui, false);
            }
        }
        if self.settings.smart_detect && self.settings.detect_on_startup {
            self.run_clipboard_detection(ui, false);
        }
    }

    fn apply_ready_update(&mut self, ui: &mut Ui<'_>) {
        match self.updater.apply_ready() {
            Ok(ApplyOutcome::RestartRequired) => {
                ui.close_dialog(update_dialog::UPDATE_DIALOG);
                ui.close_window();
            }
            Ok(ApplyOutcome::SavedToFolder(dir)) => {
                ui.close_dialog(update_dialog::UPDATE_DIALOG);
                ui.toast(t!("update-toast-saved", dir = dir.display().to_string()))
                    .success();
                let _ = open::that(dir);
            }
            Err(err) => {
                ui.toast(update_dialog::format_update_error(&err)).danger();
            }
        }
    }

    fn get_or_create_tool(&mut self, key: TabKey) -> &mut Box<dyn Tool> {
        self.tools
            .entry(key)
            .or_insert_with(|| tools::create(key.tool))
    }

    fn commit_recent(&mut self, id: ToolId) {
        self.settings.push_recent(id);
        self.settings_dirty = true;
    }

    fn flush_pending_recent_if_dwelled(&mut self) {
        if let Some((id, started)) = self.pending_recent
            && started.elapsed() >= RECENT_DWELL
        {
            self.pending_recent = None;
            self.commit_recent(id);
        }
    }

    /// Activates one concrete tab instance and optionally feeds it a payload.
    fn activate_tab(&mut self, key: TabKey, payload: Option<&str>) {
        self.flush_pending_recent_if_dwelled();
        self.page = Page::Tool(key);
        self.pending_recent = None;
        self.closed_tabs.retain(|&t| t != key);
        self.settings.push_recent(key.tool);
        self.settings.open_tab_key(key);
        self.tools
            .retain(|k, _| self.settings.open_tabs.contains(k));
        self.settings.last_page = Some(key);
        self.settings_dirty = true;
        let tool = self.get_or_create_tool(key);
        if let Some(text) = payload {
            tool.receive(text);
        }
    }

    /// Opens a tool via an explicit intent (quick search, start page, smart detect, file drop,
    /// cross-tool jump), reusing an existing instance when there is one.
    fn open_tool(&mut self, id: ToolId, payload: Option<&str>) -> TabKey {
        let key = self.settings.open_tab(id);
        self.activate_tab(key, payload);
        key
    }

    /// Always creates a fresh independent instance of `id` in a new tab.
    fn open_tool_instance(&mut self, id: ToolId, payload: Option<&str>) -> TabKey {
        let key = self.settings.open_tab_instance(id);
        self.activate_tab(key, payload);
        key
    }

    fn record_closed_tab(&mut self, key: TabKey) {
        self.closed_tabs.retain(|&t| t != key);
        self.closed_tabs.push(key);
        if self.closed_tabs.len() > MAX_CLOSED_TABS {
            let excess = self.closed_tabs.len() - MAX_CLOSED_TABS;
            self.closed_tabs.drain(..excess);
        }
    }

    /// Closes the tab of `id`, dropping the tool's state; the current page moves to the
    /// neighboring tab (or Home) when `id` was current.
    fn close_tab(&mut self, key: TabKey) {
        let was_open = self.settings.open_tabs.contains(&key);
        let next = self.settings.close_tab(key);
        self.tools.remove(&key);
        if was_open {
            self.record_closed_tab(key);
        }
        if self.page == Page::Tool(key) {
            self.flush_pending_recent_if_dwelled();
            self.pending_recent = None;
            self.page = next.map_or(Page::Home, Page::Tool);
            self.settings.last_page = next;
        }
        self.settings_dirty = true;
    }

    /// Closes one or more tabs, dropping their cached tool states and moving the current page to
    /// the nearest surviving tab (or Home) if the active tab was among them.
    fn close_tabs(&mut self, keys: &[TabKey]) {
        if keys.is_empty() {
            return;
        }
        if keys.len() == 1 {
            self.close_tab(keys[0]);
            return;
        }
        let active_pos = match self.page {
            Page::Tool(cur) if keys.contains(&cur) => {
                self.settings.open_tabs.iter().position(|&t| t == cur)
            }
            _ => None,
        };
        let mut removed_any = false;
        let to_remove: Vec<TabKey> = self
            .settings
            .open_tabs
            .iter()
            .copied()
            .filter(|key| keys.contains(key))
            .collect();
        for closed in to_remove {
            self.settings.open_tabs.retain(|&t| t != closed);
            self.tools.remove(&closed);
            self.record_closed_tab(closed);
            removed_any = true;
        }
        if !removed_any {
            return;
        }
        if let Some(old_pos) = active_pos {
            let next = self
                .settings
                .open_tabs
                .get(old_pos)
                .or_else(|| self.settings.open_tabs.last())
                .copied();
            self.flush_pending_recent_if_dwelled();
            self.pending_recent = None;
            self.page = next.map_or(Page::Home, Page::Tool);
            self.settings.last_page = next;
        }
        self.settings_dirty = true;
    }

    /// Closes every tab to the left of `id`, dropping their cached tool states.
    fn close_tabs_to_left(&mut self, id: TabKey) {
        let removed = self.settings.close_tabs_to_left(id);
        if removed.is_empty() {
            return;
        }
        let mut active_removed = false;
        for closed in removed {
            if self.page == Page::Tool(closed) {
                active_removed = true;
            }
            self.tools.remove(&closed);
            self.record_closed_tab(closed);
        }
        if active_removed {
            self.flush_pending_recent_if_dwelled();
            self.pending_recent = None;
            self.page = Page::Tool(id);
            self.settings.last_page = Some(id);
        }
        self.settings_dirty = true;
    }

    /// Closes every tab to the right of `id`, dropping their cached tool states.
    fn close_tabs_to_right(&mut self, id: TabKey) {
        let removed = self.settings.close_tabs_to_right(id);
        if removed.is_empty() {
            return;
        }
        let mut active_removed = false;
        for closed in removed {
            if self.page == Page::Tool(closed) {
                active_removed = true;
            }
            self.tools.remove(&closed);
            self.record_closed_tab(closed);
        }
        if active_removed {
            self.flush_pending_recent_if_dwelled();
            self.pending_recent = None;
            self.page = Page::Tool(id);
            self.settings.last_page = Some(id);
        }
        self.settings_dirty = true;
    }

    /// Keeps only the tabs listed in `keep` open, discarding all other tool states.
    fn keep_only_tabs(&mut self, keep: &[TabKey]) {
        if keep.is_empty() {
            return;
        }
        let removed: Vec<TabKey> = self
            .settings
            .open_tabs
            .iter()
            .copied()
            .filter(|id| !keep.contains(id))
            .collect();
        if removed.is_empty() {
            return;
        }
        for closed in removed {
            self.record_closed_tab(closed);
        }
        self.tools.retain(|id, _| keep.contains(id));
        self.settings.open_tabs.retain(|id| keep.contains(id));
        let active_kept =
            matches!(self.page, Page::Tool(cur) if self.settings.open_tabs.contains(&cur));
        if !active_kept && let Some(&fallback) = self.settings.open_tabs.first() {
            self.flush_pending_recent_if_dwelled();
            self.pending_recent = None;
            self.page = Page::Tool(fallback);
            self.settings.last_page = Some(fallback);
        }
        self.settings_dirty = true;
    }

    /// Reopens the most recently closed tab if one is available.
    fn reopen_closed_tab(&mut self) {
        while let Some(key) = self.closed_tabs.pop() {
            if !self.settings.open_tabs.contains(&key) {
                self.activate_tab(key, None);
                return;
            }
        }
    }

    /// Switches directly to the 1-based tab slot (`1..=8`), or the last open tab for slot `9`.
    fn activate_tab_slot(&mut self, slot: usize) {
        let target = if slot == 9 {
            self.settings.open_tabs.last().copied()
        } else {
            slot.checked_sub(1)
                .and_then(|idx| self.settings.open_tabs.get(idx).copied())
        };
        let Some(id) = target else {
            return;
        };
        if self.page == Page::Tool(id) {
            return;
        }
        self.flush_pending_recent_if_dwelled();
        self.pending_recent = None;
        self.page = Page::Tool(id);
        self.settings.last_page = Some(id);
        self.settings_dirty = true;
    }

    /// Reads the clipboard, detects its format, and jumps directly to the top suggested tool.
    fn smart_paste_from_clipboard(&mut self, ui: &mut Ui<'_>) {
        let Some(clip) = ui.clipboard_text() else {
            ui.toast(t!("app-detect-none"));
            return;
        };
        if self.detect_text(&clip)
            && let Some(&top) = self.detect.suggestions.first()
        {
            self.open_tool(top, Some(&clip));
        } else {
            ui.toast(t!("app-detect-none"));
        }
    }

    /// Moves to the next (`step = 1`) or previous (`step = -1`) tab, wrapping through Home.
    fn cycle_tab(&mut self, step: isize) {
        let mut pages = vec![Page::Home];
        pages.extend(self.settings.open_tabs.iter().map(|&id| Page::Tool(id)));
        let at = pages.iter().position(|&p| p == self.page).unwrap_or(0) as isize;
        let len = pages.len() as isize;
        let next = pages[((at + step).rem_euclid(len)) as usize];
        self.flush_pending_recent_if_dwelled();
        self.pending_recent = None;
        self.page = next;
        self.settings.last_page = match next {
            Page::Tool(id) => Some(id),
            Page::Home => None,
        };
        self.settings_dirty = true;
    }

    fn route_dropped_files(&mut self, ui: &mut Ui<'_>, dropped: &[PathBuf]) {
        if dropped.is_empty() {
            return;
        }
        if !self.settings.welcome_shown {
            self.settings.welcome_shown = true;
            self.settings_dirty = true;
        }
        if let Page::Tool(id) = self.page {
            let handled = self.get_or_create_tool(id).files_dropped(dropped);
            if handled {
                self.pending_recent = None;
                self.commit_recent(id.tool);
            } else {
                ui.toast(t!("app-drop-unsupported")).warning();
            }
            return;
        }
        self.route_files_by_type(ui, dropped);
    }

    /// Opens files in the tool that matches the first file's extension.
    fn route_files_by_type(&mut self, ui: &mut Ui<'_>, files: &[PathBuf]) {
        let Some(first) = files.first() else {
            return;
        };
        let ext = first
            .extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();

        match ext.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "ico" => {
                let key = self.open_tool(ToolId::Base64Image, None);
                self.get_or_create_tool(key).files_dropped(files);
            }
            "pem" | "crt" | "cer" | "der" => {
                let key = self.open_tool(ToolId::CertInspector, None);
                self.get_or_create_tool(key).files_dropped(files);
            }
            "json" => self.open_text_file_in(ui, first, ToolId::JsonFormatter),
            "yaml" | "yml" => self.open_text_file_in(ui, first, ToolId::JsonYaml),
            "toml" => self.open_text_file_in(ui, first, ToolId::JsonToml),
            "csv" | "tsv" => self.open_text_file_in(ui, first, ToolId::CsvJson),
            "xml" | "xsd" => self.open_text_file_in(ui, first, ToolId::XmlFormatter),
            "sql" => self.open_text_file_in(ui, first, ToolId::SqlFormatter),
            "md" | "markdown" => self.open_text_file_in(ui, first, ToolId::Markdown),
            _ => {
                let key = self.open_tool(ToolId::Hash, None);
                self.get_or_create_tool(key).files_dropped(files);
            }
        }
    }

    fn open_text_file_in(&mut self, ui: &mut Ui<'_>, path: &PathBuf, id: ToolId) {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                self.open_tool(id, Some(&text));
            }
            Err(err) => {
                ui.toast(t!("common-read-error"))
                    .danger()
                    .description(err.to_string());
            }
        }
    }

    fn save_settings_if_dirty(&mut self) {
        if !self.settings_dirty {
            return;
        }
        self.settings_dirty = false;
        if let Some(path) = &self.settings_path {
            let _ = self.settings.save_to(path);
        }
    }

    fn toggle_pin(&mut self, ui: &mut Ui<'_>) {
        self.settings.always_on_top = !self.settings.always_on_top;
        ui.set_always_on_top(self.settings.always_on_top);
        self.settings_dirty = true;
    }

    /// Draws the content card: the tab bar, then the start page or the current tool.
    fn show_content(
        &mut self,
        ui: &mut Ui<'_>,
        show_sidebar_expand: bool,
        home_events: &mut home::HomeEvents,
        header_events: &mut header::HeaderEvents,
        tab_events: &mut tabs::TabEvents,
        tool_interacted: &mut bool,
    ) {
        let can_reopen = self
            .closed_tabs
            .iter()
            .any(|id| !self.settings.open_tabs.contains(id));
        *tab_events = tabs::show(ui, self.page, &self.settings.open_tabs, can_reopen, |ui| {
            if show_sidebar_expand {
                ui.button(t!("app-sidebar-expand"))
                    .ghost()
                    .icon(IconName::SidebarCollapsed)
                    .icon_only()
                    .tooltip(t!("app-sidebar-expand"))
                    .action(Command::ToggleSidebar);
                ui.row().w(4).children(|_| {});
            }
        });
        match self.page {
            Page::Home => {
                *home_events = home::show(ui, &self.settings, &self.detect);
            }
            Page::Tool(key) => {
                let info = meta(key.tool);
                let is_fav = self.settings.is_favorite(key.tool);
                let body_h = self.tool_body_h;
                let (_, body_resp) = ui.column().fill().children_with_response(|ui| {
                    ui.scroll()
                        .fill()
                        .scrollbar(cpui::Scrollbar::Scroll)
                        .px(BODY_PAD_X)
                        .pt(BODY_PAD_TOP)
                        .pb(BODY_PAD_BOTTOM)
                        .gap(BODY_GAP)
                        .children(|ui| {
                            let (ev, header_rect) = header::tool_header(ui, info, is_fav);
                            *header_events = ev;
                            // Compute viewport geometry BEFORE `tool.ui()` so `content_top` comes
                            // from the same previous layout pass as every child's `rect()`. Both
                            // `header_rect.y` and child `rect.y` shift by `-scroll_y`, canceling
                            // scroll out exactly, while `visible_h` comes from the fixed outer
                            // viewport height (`body_h`) so scrolling never resizes text areas.
                            if body_h > 0.0 && header_rect.h > 0.0 {
                                let content_top = header_rect.y + header_rect.h + BODY_GAP;
                                let visible_h = (body_h
                                    - BODY_PAD_TOP
                                    - BODY_PAD_BOTTOM
                                    - header_rect.h
                                    - BODY_GAP)
                                    .max(0.0);
                                widgets::set_viewport(content_top, visible_h);
                            } else {
                                widgets::set_viewport(0.0, 0.0);
                            }
                            widgets::set_syntax_highlight(self.settings.syntax_highlight);
                            let settings_ref = &self.settings;
                            let nav_slot = &mut self.pending_nav;
                            let nav_new_slot = &mut self.pending_nav_new;
                            let action_slot = &mut self.pending_settings_action;
                            let tool = self
                                .tools
                                .entry(key)
                                .or_insert_with(|| tools::create(key.tool));
                            let mut cx = ToolCx {
                                settings: settings_ref,
                                navigate: nav_slot,
                                navigate_new: nav_new_slot,
                                settings_action: action_slot,
                                content_width: (self.tool_content_w - 2.0 * BODY_PAD_X).max(240.0),
                            };
                            ui.column().w_fill().gap(20).children(|ui| {
                                ui.key(("tool", key), |ui| {
                                    tool.ui(ui, &mut cx);
                                });
                            });
                        });
                });
                let new_body_h = body_resp.rect().h;
                let new_body_w = body_resp.rect().w;
                if new_body_h > 0.0 && (new_body_h - self.tool_body_h).abs() > 0.5 {
                    self.tool_body_h = new_body_h;
                    ui.request_repaint();
                }
                if new_body_w > 0.0 && (new_body_w - self.tool_content_w).abs() > 0.5 {
                    self.tool_content_w = new_body_w;
                    ui.request_repaint();
                }
                if body_resp.pressed() || body_resp.clicked() {
                    *tool_interacted = true;
                }
            }
        }
    }
}

/// The draggable gap between the sidebar and content cards; updates `width` while dragged and
/// resets it on double-click.
fn splitter(ui: &mut Ui<'_>, width: &mut f32, enabled: bool) {
    let (_, resp) = ui
        .row()
        .w(ISLAND_GAP)
        .h_fill()
        .children_with_response(|_| {});
    if !enabled {
        return;
    }
    if resp.hovered() || resp.pressed() {
        ui.set_cursor(CursorIcon::ResizeHorizontal);
    }
    if resp.double_clicked() {
        *width = DEFAULT_SIDEBAR_WIDTH;
    } else if resp.pressed()
        && let Some((x, _)) = ui.pointer()
    {
        *width = (x - 1.5 * ISLAND_GAP)
            .round()
            .clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
    }
}

impl App for FeatherKit {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.first_frame {
            self.apply_startup(ui);
        }

        if let Some(event) = self.updater.poll(self.settings.skipped_version.as_deref()) {
            match event {
                UpdateEvent::UpToDate => {
                    ui.toast(t!("update-toast-uptodate")).success();
                }
                UpdateEvent::Available { version, manual } => {
                    if manual {
                        ui.open_dialog(update_dialog::UPDATE_DIALOG);
                    } else {
                        ui.toast(t!("update-toast-available", version = version));
                    }
                }
                UpdateEvent::CheckFailed { error } => {
                    ui.toast(update_dialog::format_update_error(&error))
                        .danger();
                }
                UpdateEvent::DownloadReady { version } => {
                    ui.toast(t!("update-toast-ready", version = version))
                        .success();
                }
                UpdateEvent::DownloadFailed { error } => {
                    if error == updater::UpdateError::Cancelled {
                        ui.toast(t!("update-toast-cancelled"));
                    } else {
                        ui.toast(update_dialog::format_update_error(&error))
                            .danger();
                    }
                }
            }
        }

        let onboarding = !self.settings.welcome_shown;

        // Global shortcuts (disabled while onboarding is open)
        if !onboarding {
            if ui.action(Command::FocusSearch) {
                self.quick_search.open();
            }
            if ui.action(Command::OpenSettings) {
                self.settings_open = !self.settings_open;
            }
            if ui.action(Command::GoHome) {
                self.flush_pending_recent_if_dwelled();
                self.set_page(Page::Home);
            }
            if ui.action(Command::ToggleOnTop) {
                self.toggle_pin(ui);
            }
            if ui.action(Command::ToggleSidebar) {
                self.settings.sidebar_collapsed = !self.settings.sidebar_collapsed;
                self.settings_dirty = true;
            }
            if ui.action(Command::CloseTab)
                && let Page::Tool(id) = self.page
            {
                self.close_tab(id);
            }
            if ui.action(Command::ReopenTab) {
                self.reopen_closed_tab();
            }
            if ui.action(Command::NextTab) {
                self.cycle_tab(1);
            }
            if ui.action(Command::PrevTab) {
                self.cycle_tab(-1);
            }
            for (slot, cmd) in [
                (1, Command::Tab1),
                (2, Command::Tab2),
                (3, Command::Tab3),
                (4, Command::Tab4),
                (5, Command::Tab5),
                (6, Command::Tab6),
                (7, Command::Tab7),
                (8, Command::Tab8),
                (9, Command::Tab9),
            ] {
                if ui.action(cmd) {
                    self.activate_tab_slot(slot);
                }
            }
            if ui.action(Command::SmartPaste) {
                self.smart_paste_from_clipboard(ui);
            }
            if ui.action(Command::CopyOutput)
                && let Page::Tool(id) = self.page
                && let Some(tool) = self.tools.get(&id)
                && let Some(text) = tool.output_text()
            {
                ui.copy_text(text);
                ui.toast(t!("common-copied")).success();
                if self.pending_recent.is_some_and(|(pid, _)| pid == id.tool) {
                    self.pending_recent = None;
                    self.commit_recent(id.tool);
                }
            }
        }

        let use_custom_titlebar =
            !self.settings.use_system_titlebar && window_chrome::supports_frameless();

        let prev_page = self.page;
        let prev_sidebar_w = self.sidebar_w;

        let mut titlebar_events = titlebar::TitleBarEvents::default();
        let mut welcome_events = welcome::WelcomeEvents::default();
        let mut sidebar_events = sidebar::SidebarEvents::default();
        let mut home_events = home::HomeEvents::default();
        let mut header_events = header::HeaderEvents::default();
        let mut tab_events = tabs::TabEvents::default();
        let mut status_events = status_bar::StatusEvents::default();
        let mut tool_interacted = false;

        let t = ui.theme();
        let collapsed = self.settings.sidebar_collapsed;
        let shown = ui.animate("sidebar-shown", if collapsed { 0.0 } else { 1.0 });

        ui.column().fill().bg(t.background).children(|ui| {
            if use_custom_titlebar {
                titlebar_events = titlebar::show(ui, collapsed, onboarding);
            }

            ui.row()
                .fill()
                .px(ISLAND_GAP)
                .when(!use_custom_titlebar, |r| r.pt(ISLAND_GAP))
                .when(onboarding, |r| r.pb(ISLAND_GAP))
                .items_stretch()
                .children(|ui| {
                    if onboarding {
                        ui.column()
                            .fill()
                            .bg_surface()
                            .rounded(RADIUS_CARD)
                            .overflow_hidden()
                            .children(|ui| {
                                welcome_events = welcome::show(ui, &mut self.settings);
                            });
                        return;
                    }

                    if shown > 0.0 {
                        // Like Winc, the sidebar yields to the content on narrow windows.
                        let room = (ui.window_size().0 - 2.0 * ISLAND_GAP - 520.0).round();
                        let full = self.sidebar_w.min(room).max(SIDEBAR_MIN_WIDTH);
                        let visible = (full * shown).round();
                        ui.row()
                            .w(visible)
                            .h_fill()
                            .overflow_hidden()
                            .justify_end()
                            .children(|ui| {
                                ui.column()
                                    .w(full)
                                    .h_fill()
                                    .bg_surface()
                                    .rounded(RADIUS_CARD)
                                    .opacity(shown)
                                    .children(|ui| {
                                        sidebar_events = sidebar::show(
                                            ui,
                                            &mut self.page,
                                            &self.settings,
                                            !use_custom_titlebar,
                                        );
                                    });
                            });
                        let mut w = self.sidebar_w;
                        splitter(ui, &mut w, shown >= 1.0);
                        self.sidebar_w = w;
                    }

                    ui.column()
                        .fill()
                        .bg_surface()
                        .rounded(RADIUS_CARD)
                        .overflow_hidden()
                        .children(|ui| {
                            self.show_content(
                                ui,
                                collapsed && !use_custom_titlebar,
                                &mut home_events,
                                &mut header_events,
                                &mut tab_events,
                                &mut tool_interacted,
                            );
                        });
                });

            if !onboarding {
                let output = match self.page {
                    Page::Tool(id) => self.tools.get(&id).and_then(|tool| tool.output_text()),
                    Page::Home => None,
                };
                let info = status_bar::StatusInfo {
                    page: self.page,
                    output,
                    update: self
                        .updater
                        .badge_version(self.settings.skipped_version.as_deref()),
                    pinned: self.settings.always_on_top,
                    appearance: self.settings.appearance,
                };
                status_events = status_bar::show(ui, &info);
            }
        });

        // Status bar events
        if status_events.toggle_pin {
            self.toggle_pin(ui);
        }
        if let Some(pref) = status_events.appearance {
            self.settings.appearance = pref;
            self.settings_dirty = true;
        }
        if status_events.open_update {
            ui.open_dialog(update_dialog::UPDATE_DIALOG);
        }

        // Apply onboarding setup events
        if welcome_events.settings_changed {
            self.settings_dirty = true;
        }
        if welcome_events.chrome_changed && !self.headless {
            window_chrome::set_borderless(ui, !self.settings.use_system_titlebar);
        }

        // Persist resized sidebar width
        if (self.sidebar_w - prev_sidebar_w).abs() > 0.5 {
            self.settings.sidebar_width = self.sidebar_w;
            self.settings_dirty = true;
        }

        // Sync navigation triggered directly by sidebar items (defer recent recording to avoid
        // casual sidebar clicks polluting Recent Tools)
        if self.page != prev_page {
            self.flush_pending_recent_if_dwelled();
            match self.page {
                Page::Tool(key) => {
                    self.pending_recent = Some((key.tool, Instant::now()));
                    self.settings.open_tab_key(key);
                    self.settings.last_page = Some(key);
                    self.settings_dirty = true;
                }
                Page::Home => {
                    self.pending_recent = None;
                    self.settings.last_page = None;
                    self.settings_dirty = true;
                }
            }
        } else if let Page::Tool(key) = self.page {
            // Promote a browsed tool into Recent once the user interacts with it or dwells on it.
            if let Some((pending_id, started)) = self.pending_recent
                && pending_id == key.tool
                && (tool_interacted || started.elapsed() >= RECENT_DWELL)
            {
                self.pending_recent = None;
                self.commit_recent(key.tool);
            }
        }

        // Tab bar events
        if let Some(order) = tab_events.new_order
            && self.settings.set_tab_order(order)
        {
            self.settings_dirty = true;
        }
        if !tab_events.close_tabs.is_empty() {
            self.close_tabs(&tab_events.close_tabs);
        } else if let Some(page) = tab_events.activate
            && page != self.page
        {
            self.flush_pending_recent_if_dwelled();
            self.pending_recent = None;
            self.page = page;
            self.settings.last_page = match page {
                Page::Tool(id) => Some(id),
                Page::Home => None,
            };
            self.settings_dirty = true;
        }
        if let Some(id) = tab_events.close_left {
            self.close_tabs_to_left(id);
        }
        if let Some(id) = tab_events.close_right {
            self.close_tabs_to_right(id);
        }
        if let Some(keep) = tab_events.keep_only {
            self.keep_only_tabs(&keep);
        }
        if tab_events.close_all {
            let removed = std::mem::take(&mut self.settings.open_tabs);
            for closed in removed {
                self.record_closed_tab(closed);
            }
            self.tools.clear();
            self.pending_recent = None;
            self.page = Page::Home;
            self.settings.last_page = None;
            self.settings_dirty = true;
        }
        if tab_events.reopen_closed {
            self.reopen_closed_tab();
        }
        if tab_events.open_search {
            self.quick_search.open();
        }

        // New-tab requests (tab / sidebar context menus) always create a fresh instance.
        if let Some(key) = tab_events.open_new_instance {
            self.open_tool_instance(key.tool, None);
        }
        if let Some(id) = sidebar_events.open_new_instance {
            self.open_tool_instance(id, None);
        }

        // Sidebar Recent dropdown events
        if let Some(id) = sidebar_events.open_recent {
            self.open_tool(id, None);
        }
        if let Some(cat) = sidebar_events.toggle_category {
            self.settings.toggle_category(cat);
            self.settings_dirty = true;
        }
        if sidebar_events.clear_recent || home_events.clear_recent {
            self.settings.recent.clear();
            self.pending_recent = None;
            self.settings_dirty = true;
            ui.toast(t!("settings-clear-recent-done")).success();
        }

        // Tool heading events
        if let Page::Tool(key) = self.page
            && header_events.toggle_favorite
        {
            self.settings.toggle_favorite(key.tool);
            self.settings_dirty = true;
        }

        // Start page events
        if let Some(id) = home_events.open_tool {
            self.open_tool(id, None);
        }
        if let Some((id, payload)) = home_events.open_with_payload {
            self.open_tool(id, Some(&payload));
        }
        if home_events.dismiss_detect {
            self.detect.dismissed = true;
        }
        if titlebar_events.open_search || sidebar_events.open_search || home_events.open_search {
            self.quick_search.open();
        }
        if home_events.open_settings {
            self.settings_open = true;
        }
        if home_events.check_clipboard {
            self.run_clipboard_detection(ui, true);
        }
        if home_events.open_file {
            ui.show_file_dialog(OPEN_FILE_DIALOG, FileDialog::open_file());
        }
        if let Some(paths) = ui
            .file_dialog_result(OPEN_FILE_DIALOG)
            .map(<[PathBuf]>::to_vec)
        {
            self.route_files_by_type(ui, &paths);
        }

        // Cross-tool navigation requests
        if let Some((target_id, payload)) = self.pending_nav.take() {
            self.open_tool(target_id, Some(&payload));
        }
        if let Some((target_id, payload)) = self.pending_nav_new.take() {
            self.open_tool_instance(target_id, Some(&payload));
        }

        // Deferred settings mutations requested by tools (e.g. QR template save/delete).
        if let Some(action) = self.pending_settings_action.take() {
            match action {
                SettingsAction::SaveQrTemplate { name, content } => {
                    self.settings.save_qr_template(name, content);
                }
                SettingsAction::DeleteQrTemplate { name } => {
                    self.settings.delete_qr_template(&name);
                }
                SettingsAction::SaveQrHistory {
                    name,
                    content,
                    template_name,
                } => {
                    self.settings.save_qr_history(name, content, template_name);
                }
                SettingsAction::DeleteQrHistory { name } => {
                    self.settings.delete_qr_history(&name);
                }
                SettingsAction::ClearQrHistory => {
                    self.settings.clear_qr_history();
                }
            }
            self.settings_dirty = true;
        }

        // Settings panel
        if !onboarding {
            let settings_events = settings_page::show(
                ui,
                &mut self.settings_open,
                &mut self.settings_view,
                &mut self.settings,
                &self.updater,
            );
            if settings_events.changed {
                self.settings_dirty = true;
            }
            if settings_events.chrome_changed && !self.headless {
                window_chrome::set_borderless(ui, !self.settings.use_system_titlebar);
            }
            if settings_events.replay_welcome {
                self.settings_open = false;
                self.settings.welcome_shown = false;
                self.settings_dirty = true;
            }
            if settings_events.check_updates {
                self.updater.start_check(ui, true);
            }
            if settings_events.open_update_dialog {
                ui.open_dialog(update_dialog::UPDATE_DIALOG);
            }
            if settings_events.apply_update {
                self.apply_ready_update(ui);
            }
        }

        // Quick search palette
        if !onboarding
            && let Some(choice) =
                dialogs::quick_search_dialog(ui, &mut self.quick_search, &self.settings)
        {
            if choice.new_tab {
                self.open_tool_instance(choice.tool, None);
            } else {
                self.open_tool(choice.tool, None);
            }
        }

        // Software update modal dialog
        if !onboarding && let Some(action) = update_dialog::show(ui, &self.updater) {
            match action {
                update_dialog::UpdateDialogAction::StartDownload => {
                    self.updater.start_download(ui);
                }
                update_dialog::UpdateDialogAction::CancelDownload => {
                    self.updater.cancel_download();
                }
                update_dialog::UpdateDialogAction::ApplyReady => {
                    self.apply_ready_update(ui);
                }
                update_dialog::UpdateDialogAction::SkipVersion(tag) => {
                    self.settings.skipped_version = Some(tag);
                    self.settings_dirty = true;
                }
                update_dialog::UpdateDialogAction::OpenUrl(url) => {
                    let _ = open::that(url);
                }
            }
        }

        // File drop hover overlay
        if ui.files_hovering() {
            let t = ui.theme();
            let accent = theme::accent_line(&t);
            ui.overlay(Place::Fill)
                .center()
                .p(32)
                .bg(t.scrim)
                .children(|ui| {
                    ui.column()
                        .p(28)
                        .gap(12)
                        .center()
                        .bg_surface()
                        .border(2, accent)
                        .rounded(theme::RADIUS_PANEL)
                        .children(|ui| {
                            ui.icon(IconName::Upload).size(32).text_color(accent);
                            ui.heading(t!("app-drop-hint"));
                        });
                });
        }

        let dropped: Vec<PathBuf> = ui.dropped_files().to_vec();
        self.route_dropped_files(ui, &dropped);

        self.save_settings_if_dirty();
    }
}
