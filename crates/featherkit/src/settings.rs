//! Application settings model and tolerant TOML persistence.

use std::fs;
use std::path::{Path, PathBuf};

use cpui::Appearance;
use serde::{Deserialize, Serialize};

use crate::app::TabKey;
use crate::registry::{Category, ToolId};
use crate::theme::{DEFAULT_FONT_SIZE, DarkTheme, LightTheme};

/// Maximum number of recently used tools retained.
pub const MAX_RECENT_TOOLS: usize = 6;
/// Maximum number of saved QR templates retained.
pub const MAX_QR_TEMPLATES: usize = 50;
/// Maximum number of QR generation-history entries retained.
pub const MAX_QR_HISTORY: usize = 10;
/// Maximum number of tool tabs kept open; opening another closes the oldest one.
pub const MAX_OPEN_TABS: usize = 12;
/// Default sidebar width in logical pixels.
pub const DEFAULT_SIDEBAR_WIDTH: f32 = 260.0;
/// Allowed sidebar width bounds.
pub const SIDEBAR_MIN_WIDTH: f32 = 220.0;
pub const SIDEBAR_MAX_WIDTH: f32 = 360.0;

/// User theme appearance preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppearancePref {
    #[default]
    System,
    Light,
    Dark,
}

impl From<AppearancePref> for Appearance {
    fn from(pref: AppearancePref) -> Self {
        match pref {
            AppearancePref::System => Appearance::System,
            AppearancePref::Light => Appearance::Light,
            AppearancePref::Dark => Appearance::Dark,
        }
    }
}

/// A persisted QR template with its display name and `{{field}}` text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedQrTemplate {
    pub name: String,
    pub content: String,
}

/// A saved QR generation record: the resolved content that was encoded, plus its optional source
/// template. Older settings files without `template_name` load with `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedQrHistory {
    pub name: String,
    pub content: String,
    #[serde(default)]
    pub template_name: Option<String>,
}

/// Persistent application settings stored in `%APPDATA%\FeatherKit\settings.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Language tag override (`Some("en-US")`, `Some("zh-CN")`), or `None` for system language.
    pub language: Option<String>,
    /// System / Light / Dark appearance.
    pub appearance: AppearancePref,
    /// Theme used in light appearance.
    pub light_theme: LightTheme,
    /// Theme used in dark appearance.
    pub dark_theme: DarkTheme,
    /// Base body font size (12.0..=18.0).
    pub font_size: f32,
    /// Compact control density.
    pub compact: bool,
    /// Colorize structured text (JSON, YAML, SQL, code, etc.) in tool editors.
    pub syntax_highlight: bool,
    /// Enable clipboard smart detection.
    pub smart_detect: bool,
    /// Run smart detection once on startup.
    pub detect_on_startup: bool,
    /// Show recently used tools in sidebar and home page.
    pub show_recent: bool,
    /// Keep window above other windows.
    pub always_on_top: bool,
    /// Use the OS native window frame/title bar instead of custom frameless chrome.
    pub use_system_titlebar: bool,
    /// Pinned favorite tools.
    #[serde(with = "tolerant_tool_vec")]
    pub favorites: Vec<ToolId>,
    /// Recently opened tools, most recent first.
    #[serde(with = "tolerant_tool_vec")]
    pub recent: Vec<ToolId>,
    /// Saved sidebar width (expanded mode).
    pub sidebar_width: f32,
    /// Whether the sidebar is hidden.
    pub sidebar_collapsed: bool,
    /// Tool tab instances open in the content card, in display order.
    #[serde(with = "tolerant_tab_vec")]
    pub open_tabs: Vec<TabKey>,
    /// Last opened tab instance (restored on launch).
    #[serde(with = "tolerant_tab_opt")]
    pub last_page: Option<TabKey>,
    /// Whether the first-start welcome screen has already been completed.
    pub welcome_shown: bool,
    /// Sidebar categories folded by the user, stored as their stable label ids.
    pub collapsed_categories: Vec<String>,
    /// Opt-in startup check against GitHub Releases (disabled by default to stay 100% offline).
    pub check_updates_on_startup: bool,
    /// Release version tag the user explicitly chose to skip during silent startup checks.
    pub skipped_version: Option<String>,
    /// User-saved QR code templates (name + `{{field}}` text).
    pub qr_templates: Vec<SavedQrTemplate>,
    /// Saved QR generation history (display name + resolved content), newest first.
    pub qr_history: Vec<SavedQrHistory>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            appearance: AppearancePref::System,
            light_theme: LightTheme::Daylight,
            dark_theme: DarkTheme::Night,
            font_size: DEFAULT_FONT_SIZE,
            compact: false,
            syntax_highlight: true,
            smart_detect: true,
            detect_on_startup: true,
            show_recent: true,
            always_on_top: false,
            use_system_titlebar: false,
            favorites: Vec::new(),
            recent: Vec::new(),
            sidebar_width: DEFAULT_SIDEBAR_WIDTH,
            sidebar_collapsed: false,
            open_tabs: Vec::new(),
            last_page: None,
            welcome_shown: false,
            collapsed_categories: Vec::new(),
            check_updates_on_startup: false,
            skipped_version: None,
            qr_templates: Vec::new(),
            qr_history: Vec::new(),
        }
    }
}

impl Settings {
    /// Returns in-memory settings for automated tests (welcome already dismissed).
    pub fn for_test() -> Self {
        Self {
            smart_detect: false,
            detect_on_startup: false,
            welcome_shown: true,
            ..Self::default()
        }
    }

    /// Returns the platform configuration directory for FeatherKit.
    pub fn config_dir() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("FeatherKit"))
    }

    /// Returns the full path to `settings.toml`.
    pub fn default_path() -> Option<PathBuf> {
        Self::config_dir().map(|dir| dir.join("settings.toml"))
    }

    /// Loads settings from the default location, falling back to defaults on any error.
    pub fn load_default() -> (Self, Option<PathBuf>) {
        let Some(path) = Self::default_path() else {
            return (Self::default(), None);
        };
        let settings = Self::load_from(&path).unwrap_or_default();
        (settings, Some(path))
    }

    /// Loads settings from `path`.
    pub fn load_from(path: &Path) -> Option<Self> {
        let content = fs::read_to_string(path).ok()?;
        let mut settings: Self = toml::from_str(&content).ok()?;
        settings.sanitize();
        Some(settings)
    }

    /// Saves settings atomically (write `.tmp` then rename).
    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let encoded = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, encoded)?;
        if path.exists() {
            let _ = fs::remove_file(path);
        }
        fs::rename(&tmp, path)
    }

    /// Clamps numeric fields and deduplicates lists.
    pub fn sanitize(&mut self) {
        self.font_size = self.font_size.clamp(12.0, 18.0);
        self.sidebar_width = self
            .sidebar_width
            .clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
        // The standalone QR page was folded into QR Template Studio; migrate old references.
        for id in self.favorites.iter_mut().chain(self.recent.iter_mut()) {
            *id = visible_tool(*id);
        }
        for key in &mut self.open_tabs {
            key.tool = visible_tool(key.tool);
        }
        if let Some(key) = &mut self.last_page {
            key.tool = visible_tool(key.tool);
        }
        dedup_in_place(&mut self.favorites);
        dedup_in_place(&mut self.recent);
        let mut seen_tabs = std::collections::HashSet::new();
        self.open_tabs.retain(|key| seen_tabs.insert(*key));
        self.recent.truncate(MAX_RECENT_TOOLS);
        self.open_tabs.truncate(MAX_OPEN_TABS);
        if let Some(key) = self.last_page
            && !self.open_tabs.contains(&key)
        {
            self.open_tab_key(key);
        }
        let mut seen_templates = std::collections::HashSet::new();
        self.qr_templates
            .retain(|t| seen_templates.insert(t.name.clone()));
        self.qr_templates.truncate(MAX_QR_TEMPLATES);
        let mut seen_history = std::collections::HashSet::new();
        self.qr_history
            .retain(|h| seen_history.insert(h.name.clone()));
        self.qr_history.truncate(MAX_QR_HISTORY);
    }

    /// Returns a saved QR template by name.
    pub fn qr_template(&self, name: &str) -> Option<&SavedQrTemplate> {
        self.qr_templates.iter().find(|t| t.name == name)
    }

    /// Adds or replaces a QR template by name, keeping the list capped.
    pub fn save_qr_template(&mut self, name: String, content: String) {
        if let Some(existing) = self.qr_templates.iter_mut().find(|t| t.name == name) {
            existing.content = content;
            return;
        }
        self.qr_templates.push(SavedQrTemplate { name, content });
        if self.qr_templates.len() > MAX_QR_TEMPLATES {
            self.qr_templates.remove(0);
        }
    }

    /// Deletes a saved QR template by name. Returns `true` if one was removed.
    pub fn delete_qr_template(&mut self, name: &str) -> bool {
        if let Some(pos) = self.qr_templates.iter().position(|t| t.name == name) {
            self.qr_templates.remove(pos);
            true
        } else {
            false
        }
    }

    /// Adds a QR history entry (newest first), replacing an existing entry with the same name.
    pub fn save_qr_history(
        &mut self,
        name: String,
        content: String,
        template_name: Option<String>,
    ) {
        self.qr_history.retain(|h| h.name != name);
        self.qr_history.insert(
            0,
            SavedQrHistory {
                name,
                content,
                template_name,
            },
        );
        if self.qr_history.len() > MAX_QR_HISTORY {
            self.qr_history.truncate(MAX_QR_HISTORY);
        }
    }

    /// Deletes a QR history entry by name. Returns `true` if one was removed.
    pub fn delete_qr_history(&mut self, name: &str) -> bool {
        if let Some(pos) = self.qr_history.iter().position(|h| h.name == name) {
            self.qr_history.remove(pos);
            true
        } else {
            false
        }
    }

    /// Removes every QR history entry.
    pub fn clear_qr_history(&mut self) {
        self.qr_history.clear();
    }

    /// Returns whether the sidebar group for `cat` is folded.
    pub fn is_category_collapsed(&self, cat: Category) -> bool {
        self.collapsed_categories
            .iter()
            .any(|k| k == cat.label_id())
    }

    /// Folds or unfolds the sidebar group for `cat`.
    pub fn toggle_category(&mut self, cat: Category) {
        let key = cat.label_id();
        if let Some(pos) = self.collapsed_categories.iter().position(|k| k == key) {
            self.collapsed_categories.remove(pos);
        } else {
            self.collapsed_categories.push(key.to_owned());
        }
    }

    /// Returns whether `id` is pinned as a favorite.
    pub fn is_favorite(&self, id: ToolId) -> bool {
        self.favorites.contains(&id)
    }

    /// Toggles `id` in `favorites` and returns the new favorite state.
    pub fn toggle_favorite(&mut self, id: ToolId) -> bool {
        if let Some(pos) = self.favorites.iter().position(|&item| item == id) {
            self.favorites.remove(pos);
            false
        } else {
            self.favorites.push(id);
            true
        }
    }

    /// Reuses the first open instance of `tool`, or opens its primary instance. The returned
    /// [`TabKey`] identifies the concrete tab that should become current.
    pub fn open_tab(&mut self, tool: impl Into<TabKey>) -> TabKey {
        let tool = tool.into();
        if let Some(key) = self
            .open_tabs
            .iter()
            .copied()
            .find(|key| key.tool == tool.tool)
        {
            return key;
        }
        self.open_tab_instance(tool.tool)
    }

    /// Always creates a fresh instance of `tool`, even when another instance is already open.
    pub fn open_tab_instance(&mut self, tool: ToolId) -> TabKey {
        let seq = self
            .open_tabs
            .iter()
            .filter(|key| key.tool == tool)
            .map(|key| key.seq + 1)
            .max()
            .unwrap_or(0);
        let key = TabKey::new(tool, seq);
        self.open_tab_key(key);
        key
    }

    /// Ensures one concrete tab instance is open, applying the [`MAX_OPEN_TABS`] cap.
    pub fn open_tab_key(&mut self, key: TabKey) {
        if self.open_tabs.contains(&key) {
            return;
        }
        self.open_tabs.push(key);
        if self.open_tabs.len() > MAX_OPEN_TABS {
            self.open_tabs.remove(0);
        }
        if self.last_page.is_none() {
            self.last_page = Some(key);
        }
    }

    /// Closes the tab for `key` and returns the tab that should become current if `key` was the
    /// current one: its right neighbor, else its left neighbor, else `None`.
    pub fn close_tab(&mut self, key: impl Into<TabKey>) -> Option<TabKey> {
        let key = key.into();
        let pos = self.open_tabs.iter().position(|&t| t == key)?;
        self.open_tabs.remove(pos);
        if self.last_page == Some(key) {
            let next = self
                .open_tabs
                .get(pos)
                .or_else(|| pos.checked_sub(1).and_then(|p| self.open_tabs.get(p)))
                .copied();
            self.last_page = next;
        }
        self.open_tabs
            .get(pos)
            .or_else(|| pos.checked_sub(1).and_then(|p| self.open_tabs.get(p)))
            .copied()
    }

    /// Reorders the tab at `from` to `to`; returns `true` when the list order changed.
    pub fn move_tab(&mut self, from: usize, to: usize) -> bool {
        if from >= self.open_tabs.len() || to >= self.open_tabs.len() || from == to {
            return false;
        }
        let item = self.open_tabs.remove(from);
        self.open_tabs.insert(to, item);
        true
    }

    /// Replaces the open tab order with `order` when it is a permutation of the current tabs;
    /// returns `true` when the order actually changed.
    pub fn set_tab_order<I>(&mut self, order: I) -> bool
    where
        I: IntoIterator,
        I::Item: Into<TabKey>,
    {
        let order: Vec<TabKey> = order.into_iter().map(Into::into).collect();
        if order.len() != self.open_tabs.len() || order == self.open_tabs {
            return false;
        }
        if !order.iter().all(|key| self.open_tabs.contains(key)) {
            return false;
        }
        self.open_tabs = order;
        true
    }

    /// Closes every tab to the left of `key` and returns the removed tabs in their original order.
    pub fn close_tabs_to_left(&mut self, key: impl Into<TabKey>) -> Vec<TabKey> {
        let key = key.into();
        let Some(pos) = self.open_tabs.iter().position(|&t| t == key) else {
            return Vec::new();
        };
        if pos == 0 {
            return Vec::new();
        }
        self.open_tabs.drain(..pos).collect()
    }

    /// Closes every tab to the right of `key` and returns the removed tabs in their original order.
    pub fn close_tabs_to_right(&mut self, key: impl Into<TabKey>) -> Vec<TabKey> {
        let key = key.into();
        let Some(pos) = self.open_tabs.iter().position(|&t| t == key) else {
            return Vec::new();
        };
        if pos + 1 >= self.open_tabs.len() {
            return Vec::new();
        }
        self.open_tabs.split_off(pos + 1)
    }

    /// Moves `id` to the front of `recent`, keeping at most [`MAX_RECENT_TOOLS`].
    pub fn push_recent(&mut self, id: ToolId) {
        self.recent.retain(|&item| item != id);
        self.recent.insert(0, id);
        self.recent.truncate(MAX_RECENT_TOOLS);
    }
}

/// Maps retired tool entries onto their replacement so old settings keep working.
fn visible_tool(id: ToolId) -> ToolId {
    if id == ToolId::Qr {
        ToolId::QrTemplate
    } else {
        id
    }
}

fn dedup_in_place(items: &mut Vec<ToolId>) {
    let mut seen = Vec::with_capacity(items.len());
    items.retain(|&item| {
        if seen.contains(&item) {
            false
        } else {
            seen.push(item);
            true
        }
    });
}

mod tolerant_tool_vec {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::registry::ToolId;

    pub fn serialize<S: Serializer>(tools: &[ToolId], serializer: S) -> Result<S::Ok, S::Error> {
        let keys: Vec<&'static str> = tools.iter().map(|t| t.key()).collect();
        keys.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<ToolId>, D::Error> {
        let keys = Vec::<String>::deserialize(deserializer)?;
        Ok(keys
            .into_iter()
            .filter_map(|k| ToolId::from_key(&k))
            .collect())
    }
}

mod tolerant_tab_vec {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::app::TabKey;

    pub fn serialize<S: Serializer>(tabs: &[TabKey], serializer: S) -> Result<S::Ok, S::Error> {
        let keys: Vec<String> = tabs.iter().map(|t| t.storage_key()).collect();
        keys.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<TabKey>, D::Error> {
        let keys = Vec::<String>::deserialize(deserializer)?;
        Ok(keys
            .into_iter()
            .filter_map(|k| TabKey::from_storage_key(&k))
            .collect())
    }
}

mod tolerant_tab_opt {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::app::TabKey;

    pub fn serialize<S: Serializer>(
        tab: &Option<TabKey>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        tab.map(TabKey::storage_key).serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<TabKey>, D::Error> {
        let key = Option::<String>::deserialize(deserializer)?;
        Ok(key.and_then(|k| TabKey::from_storage_key(&k)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_tool_ids_are_ignored_gracefully() {
        let raw = r#"
            font_size = 24.0
            favorites = ["base64-text", "future-tool-v99"]
            recent = ["jwt", "unknown"]
            last_page = "does-not-exist"
        "#;
        let mut s: Settings = toml::from_str(raw).unwrap();
        s.sanitize();
        assert_eq!(s.font_size, 18.0);
        assert_eq!(s.favorites, vec![ToolId::Base64Text]);
        assert_eq!(s.recent, vec![ToolId::Jwt]);
        assert_eq!(s.last_page, None);
    }

    #[test]
    fn legacy_accent_field_is_ignored() {
        let raw = r#"
            accent = "violet"
            light_theme = "paper"
            dark_theme = "unknown"
        "#;
        let s: Settings = toml::from_str(raw).unwrap();
        assert_eq!(s.light_theme, LightTheme::Paper);
        assert_eq!(s.dark_theme, DarkTheme::Night);
    }

    #[test]
    fn tabs_open_close_and_cap() {
        let mut s = Settings::default();
        s.open_tab(ToolId::Jwt);
        s.open_tab(ToolId::Hash);
        s.open_tab(ToolId::Jwt);
        assert_eq!(s.open_tabs, vec![ToolId::Jwt, ToolId::Hash]);
        s.open_tab(ToolId::Uuid);
        assert_eq!(s.close_tab(ToolId::Hash), Some(TabKey::from(ToolId::Uuid)));
        assert_eq!(s.close_tab(ToolId::Uuid), Some(TabKey::from(ToolId::Jwt)));
        assert_eq!(s.close_tab(ToolId::Jwt), None);
        assert_eq!(s.close_tab(ToolId::Jwt), None);
        for meta in crate::registry::TOOLS {
            s.open_tab(meta.id);
        }
        assert_eq!(s.open_tabs.len(), MAX_OPEN_TABS);
        assert_eq!(
            s.open_tabs.last(),
            crate::registry::TOOLS
                .last()
                .map(|m| TabKey::from(m.id))
                .as_ref()
        );
    }

    #[test]
    fn tabs_move_and_close_to_right() {
        let mut s = Settings::default();
        s.open_tab(ToolId::Jwt);
        s.open_tab(ToolId::Hash);
        s.open_tab(ToolId::Uuid);
        s.open_tab(ToolId::Url);

        assert!(s.move_tab(0, 2));
        assert_eq!(
            s.open_tabs,
            vec![ToolId::Hash, ToolId::Uuid, ToolId::Jwt, ToolId::Url]
        );
        assert!(!s.move_tab(1, 1));
        assert!(!s.move_tab(0, 99));

        let removed = s.close_tabs_to_right(ToolId::Uuid);
        assert_eq!(removed, vec![ToolId::Jwt, ToolId::Url]);
        assert_eq!(s.open_tabs, vec![ToolId::Hash, ToolId::Uuid]);
        assert!(s.close_tabs_to_right(ToolId::Uuid).is_empty());

        s.open_tab(ToolId::Jwt);
        assert_eq!(s.close_tabs_to_left(ToolId::Hash), Vec::<ToolId>::new());
        assert_eq!(
            s.close_tabs_to_left(ToolId::Jwt),
            vec![ToolId::Hash, ToolId::Uuid]
        );
        assert_eq!(s.open_tabs, vec![ToolId::Jwt]);

        s.open_tab(ToolId::Hash);
        s.open_tab(ToolId::Uuid);
        assert!(s.set_tab_order(vec![ToolId::Uuid, ToolId::Jwt, ToolId::Hash]));
        assert_eq!(s.open_tabs, vec![ToolId::Uuid, ToolId::Jwt, ToolId::Hash]);
        assert!(!s.set_tab_order(vec![ToolId::Uuid, ToolId::Jwt, ToolId::Hash]));
        assert!(!s.set_tab_order(vec![ToolId::Url, ToolId::Jwt, ToolId::Hash]));
    }

    #[test]
    fn tab_instances_are_independent_and_persisted_with_ordinals() {
        let mut s = Settings::default();
        let first = s.open_tab(ToolId::Jwt);
        let second = s.open_tab_instance(ToolId::Jwt);
        let third = s.open_tab_instance(ToolId::Jwt);

        assert_eq!(first, TabKey::primary(ToolId::Jwt));
        assert_eq!((second.seq, third.seq), (1, 2));
        // Plain tool navigation keeps reusing the first instance.
        assert_eq!(s.open_tab(ToolId::Jwt), first);

        let encoded = toml::to_string_pretty(&s).unwrap();
        assert!(encoded.contains("\"jwt\""));
        assert!(encoded.contains("\"jwt#2\""));
        assert!(encoded.contains("\"jwt#3\""));

        let mut restored: Settings = toml::from_str(&encoded).unwrap();
        assert_eq!(restored.open_tabs, s.open_tabs);
        assert_eq!(restored.close_tab(second), Some(third));
    }

    #[test]
    fn legacy_tab_config_migrates_to_primary_instances() {
        let raw = "open_tabs = [\"jwt\", \"hash\"]\nlast_page = \"hash\"\n";
        let mut s: Settings = toml::from_str(raw).unwrap();
        s.sanitize();
        assert_eq!(
            s.open_tabs,
            vec![TabKey::primary(ToolId::Jwt), TabKey::primary(ToolId::Hash)]
        );
        assert_eq!(s.last_page, Some(TabKey::primary(ToolId::Hash)));
    }

    #[test]
    fn last_page_is_restored_as_a_tab() {
        let mut s: Settings = toml::from_str("last_page = \"jwt\"").unwrap();
        s.sanitize();
        assert_eq!(s.open_tabs, vec![ToolId::Jwt]);
    }

    #[test]
    fn recent_and_favorites_behavior() {
        let mut s = Settings::default();
        assert!(s.toggle_favorite(ToolId::Jwt));
        assert!(s.is_favorite(ToolId::Jwt));
        assert!(!s.toggle_favorite(ToolId::Jwt));
        assert!(!s.is_favorite(ToolId::Jwt));

        for id in [
            ToolId::JsonFormatter,
            ToolId::Jwt,
            ToolId::Hash,
            ToolId::Uuid,
            ToolId::Url,
            ToolId::Html,
            ToolId::Cron,
        ] {
            s.push_recent(id);
        }
        assert_eq!(s.recent.len(), MAX_RECENT_TOOLS);
        assert_eq!(s.recent[0], ToolId::Cron);
    }

    #[test]
    fn qr_history_is_newest_first_deduped_and_capped() {
        let mut s = Settings::default();
        s.save_qr_history("a".to_owned(), "content-a".to_owned(), None);
        s.save_qr_history("b".to_owned(), "content-b".to_owned(), None);
        assert_eq!(s.qr_history[0].name, "b");
        // Re-saving the same name replaces in place at the front.
        s.save_qr_history("a".to_owned(), "content-a2".to_owned(), None);
        assert_eq!(s.qr_history.len(), 2);
        assert_eq!(s.qr_history[0].content, "content-a2");
        assert_eq!(s.qr_history[1].name, "b");
        assert!(s.delete_qr_history("a"));
        assert!(!s.delete_qr_history("a"));

        // Auto-recording keeps at most MAX_QR_HISTORY entries and drops the oldest.
        let mut capped = Settings::default();
        for i in 0..(MAX_QR_HISTORY + 4) {
            capped.save_qr_history(format!("r{i}"), format!("content-{i}"), None);
        }
        assert_eq!(capped.qr_history.len(), MAX_QR_HISTORY);
        assert_eq!(
            capped.qr_history[0].name,
            format!("r{}", MAX_QR_HISTORY + 3)
        );
        assert_eq!(capped.qr_history[MAX_QR_HISTORY - 1].name, "r4");
        capped.clear_qr_history();
        assert!(capped.qr_history.is_empty());
    }

    #[test]
    fn qr_history_keeps_template_source_and_loads_legacy_entries() {
        let mut s = Settings::default();
        s.save_qr_history(
            "resolved".to_owned(),
            "resolved".to_owned(),
            Some("产品详情".to_owned()),
        );
        assert_eq!(s.qr_history[0].template_name.as_deref(), Some("产品详情"));
        let encoded = toml::to_string_pretty(&s).unwrap();
        let restored: Settings = toml::from_str(&encoded).unwrap();
        assert_eq!(restored.qr_history, s.qr_history);

        let legacy: Settings =
            toml::from_str("[[qr_history]]\nname = \"old\"\ncontent = \"old\"\n").unwrap();
        assert_eq!(legacy.qr_history[0].template_name, None);
    }

    #[test]
    fn retired_qr_tool_is_migrated_to_the_template_studio() {
        let raw = r#"
            favorites = ["qr"]
            recent = ["qr"]
            open_tabs = ["qr", "jwt"]
            last_page = "qr"
        "#;
        let mut s: Settings = toml::from_str(raw).unwrap();
        s.sanitize();
        assert_eq!(s.favorites, vec![ToolId::QrTemplate]);
        assert_eq!(s.recent, vec![ToolId::QrTemplate]);
        assert_eq!(
            s.open_tabs,
            vec![
                TabKey::primary(ToolId::QrTemplate),
                TabKey::primary(ToolId::Jwt)
            ]
        );
        assert_eq!(s.last_page, Some(TabKey::primary(ToolId::QrTemplate)));
    }

    #[test]
    fn defaults_match_winc_themes_frameless_expanded_spec() {
        let s = Settings::default();
        assert_eq!(s.light_theme, LightTheme::Daylight);
        assert_eq!(s.dark_theme, DarkTheme::Night);
        assert_eq!(s.font_size, DEFAULT_FONT_SIZE);
        assert!(!s.use_system_titlebar);
        assert!(!s.sidebar_collapsed);
        assert!(!s.welcome_shown);
        assert!(!s.check_updates_on_startup);
        assert_eq!(s.skipped_version, None);
        assert!(s.syntax_highlight);
    }

    #[test]
    fn syntax_highlight_defaults_on_and_can_be_disabled() {
        let legacy: Settings = toml::from_str("compact = true\n").unwrap();
        assert!(legacy.syntax_highlight);
        let off: Settings = toml::from_str("syntax_highlight = false\n").unwrap();
        assert!(!off.syntax_highlight);
    }
}
