//! Tool trait, runtime context, and factory dispatch for all 33 built-in tools.

pub mod base64_image;
pub mod base64_text;
pub mod cert_inspector;
pub mod chmod;
pub mod color;
pub mod color_blindness;
pub mod cron;
pub mod csv_json;
pub mod escape;
pub mod gzip;
pub mod hash;
pub mod html;
pub mod ip_cidr;
pub mod json_formatter;
pub mod json_path;
pub mod json_to_code;
pub mod json_toml;
pub mod json_yaml;
pub mod jwt;
pub mod list_compare;
pub mod lorem;
pub mod markdown;
pub mod number_base;
pub mod password;
pub mod qr;
pub mod qr_template;
pub mod query_to_json;
pub mod regex;
pub mod sql_formatter;
pub mod text_diff;
pub mod text_utils;
pub mod timestamp;
pub mod url;
pub mod uuid;
pub mod xml_formatter;

use std::path::PathBuf;

use cpui::Ui;

use crate::registry::ToolId;
use crate::settings::Settings;

/// A deferred mutation to persistent settings requested by a tool during its `ui()` pass.
///
/// The shell applies it after drawing, so tools never need a mutable borrow of `Settings`.
pub enum SettingsAction {
    /// Adds or replaces a saved QR template.
    SaveQrTemplate { name: String, content: String },
    /// Deletes a saved QR template by name.
    DeleteQrTemplate { name: String },
    /// Adds or replaces a saved QR generation-history entry. `template_name` is `Some` when the
    /// code was produced from a saved template.
    SaveQrHistory {
        name: String,
        content: String,
        template_name: Option<String>,
    },
    /// Deletes a saved QR history entry by name.
    DeleteQrHistory { name: String },
    /// Clears the whole QR generation history.
    ClearQrHistory,
}

/// Context passed from the shell into every tool's [`Tool::ui`] call.
pub struct ToolCx<'a> {
    /// Current user settings (read-only).
    pub settings: &'a Settings,
    /// Optional request to navigate to another tool and pass it text (e.g. JWT -> JSON Formatter).
    pub navigate: &'a mut Option<(ToolId, String)>,
    /// Like `navigate`, but always opens a fresh tab instance (used for parallel QR decoding).
    pub navigate_new: &'a mut Option<(ToolId, String)>,
    /// Optional deferred settings mutation, applied by the shell after `ui()`.
    pub settings_action: &'a mut Option<SettingsAction>,
    /// Measured usable width of the tool's content pane, from the shell's body
    /// layout. Tool-local width queries report the whole window instead, so tools
    /// that need adaptive columns should use this value.
    pub content_width: f32,
}

/// Interface implemented by every FeatherKit tool.
pub trait Tool {
    /// Draws the tool body inside the scrollable main pane (header is rendered by the shell).
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>);

    /// Receives text forwarded by smart detection or cross-tool navigation.
    fn receive(&mut self, _text: &str) {}

    /// Handles files dropped onto the application window while this tool is active.
    /// Returns `true` if the tool consumed the dropped files.
    fn files_dropped(&mut self, _paths: &[PathBuf]) -> bool {
        false
    }

    /// Returns the primary copyable output text for the global `Ctrl+Shift+C` shortcut.
    fn output_text(&self) -> Option<&str> {
        None
    }
}

/// Instantiates the tool corresponding to `id` on first open (lazy initialization).
pub fn create(id: ToolId) -> Box<dyn Tool> {
    match id {
        ToolId::JsonYaml => Box::new(json_yaml::JsonYamlTool::default()),
        ToolId::JsonToml => Box::new(json_toml::JsonTomlTool::default()),
        ToolId::CsvJson => Box::new(csv_json::CsvJsonTool::default()),
        ToolId::Timestamp => Box::new(timestamp::TimestampTool::default()),
        ToolId::NumberBase => Box::new(number_base::NumberBaseTool::default()),
        ToolId::Cron => Box::new(cron::CronTool::default()),
        ToolId::IpCidr => Box::new(ip_cidr::IpCidrTool::default()),
        ToolId::Chmod => Box::new(chmod::ChmodTool::default()),
        ToolId::Base64Text => Box::new(base64_text::Base64TextTool::default()),
        ToolId::Base64Image => Box::new(base64_image::Base64ImageTool::default()),
        ToolId::Url => Box::new(url::UrlTool::default()),
        ToolId::Html => Box::new(html::HtmlTool::default()),
        ToolId::Gzip => Box::new(gzip::GzipTool::default()),
        ToolId::Jwt => Box::new(jwt::JwtTool::default()),
        ToolId::CertInspector => Box::new(cert_inspector::CertInspectorTool::default()),
        ToolId::Qr => Box::new(qr::QrTool::default()),
        ToolId::QrTemplate => Box::new(qr_template::QrTemplateTool::default()),
        ToolId::QueryToJson => Box::new(query_to_json::QueryToJsonTool::default()),
        ToolId::Escape => Box::new(escape::EscapeTool::default()),
        ToolId::JsonFormatter => Box::new(json_formatter::JsonFormatterTool::default()),
        ToolId::SqlFormatter => Box::new(sql_formatter::SqlFormatterTool::default()),
        ToolId::XmlFormatter => Box::new(xml_formatter::XmlFormatterTool::default()),
        ToolId::Hash => Box::new(hash::HashTool::default()),
        ToolId::Uuid => Box::new(uuid::UuidTool::default()),
        ToolId::Lorem => Box::new(lorem::LoremTool::default()),
        ToolId::Password => Box::new(password::PasswordTool::default()),
        ToolId::JsonToCode => Box::new(json_to_code::JsonToCodeTool::default()),
        ToolId::Color => Box::new(color::ColorTool::default()),
        ToolId::ColorBlindness => Box::new(color_blindness::ColorBlindnessTool::default()),
        ToolId::Regex => Box::new(regex::RegexTool::default()),
        ToolId::JsonPath => Box::new(json_path::JsonPathTool::default()),
        ToolId::TextUtils => Box::new(text_utils::TextUtilsTool::default()),
        ToolId::TextDiff => Box::new(text_diff::TextDiffTool::default()),
        ToolId::ListCompare => Box::new(list_compare::ListCompareTool::default()),
        ToolId::Markdown => Box::new(markdown::MarkdownTool::default()),
    }
}
