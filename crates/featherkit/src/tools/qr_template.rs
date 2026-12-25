//! Offline QR template tool: decode screenshots, save `{{field}}` templates, fill fields,
//! generate codes on demand, and keep an explicit generation history.
//!
//! Layout ("preview canvas"): a large live preview plus a full-text history list on the left,
//! and a numbered step column (template / content / options / decode) on the right.

use std::collections::HashMap;
use std::fmt::Display;
use std::fs;

use cpui::{FileDialog, IconName, Ui, t};
use featherkit_core::encode::qr::{QrEcLevel, QrImage, encode_rgba_png, generate_qr};
use featherkit_core::encode::qr_decode::{DecodedQr, decode_qr_from_png};
use featherkit_core::highlight::Language;

use crate::registry::ToolId;
use crate::settings::{MAX_QR_HISTORY, SavedQrHistory, SavedQrTemplate};
use crate::tools::{SettingsAction, Tool, ToolCx};
use crate::widgets as w;
use crate::{i18n::msg, theme};

/// Default template shown on first launch.
const DEFAULT_CONTENT: &str = "https://example.com/detail?id={{id}}&name={{name}}";
/// Gap between the left canvas and the right step column.
const COLUMN_GAP: f32 = 18.0;
/// Fraction of available width given to the left canvas (left:right = 3:2).
const CANVAS_FRACTION: f32 = 0.6;
/// Minimum width of the step column so its controls never clip when the window shrinks.
const MIN_STEPS_W: f32 = 300.0;
/// Height of one decoded-result row.
const DECODE_ROW_H: f32 = 38.0;
/// File-dialog key for exporting the current code as a PNG.
const SAVE_KEY: (&str, &str) = ("qr-template", "save-png");

/// UI state for the QR template tool.
pub struct QrTemplateTool {
    /// Name used when saving the current text as a template.
    template_name: String,
    /// Current template text with `{{field}}` placeholders.
    content: String,
    /// Values keyed by placeholder field name.
    values: HashMap<String, String>,
    /// Name of the currently selected saved template (searchable combobox).
    selected: Option<String>,
    ec: QrEcLevel,
    size_px: u32,
    margin: u32,
    qr_image: Option<QrImage>,
    bitmap: Option<cpui::Bitmap>,
    /// Fully resolved text fed into the encoder on the last successful generation.
    resolved: Option<String>,
    error: Option<String>,
    /// QR codes detected from a screenshot / image file.
    decoded: Vec<DecodedQr>,
    /// Error from the last decode attempt.
    decode_error: Option<String>,
    /// Last content written into history; avoids duplicate records on repeated clicks.
    last_recorded: Option<String>,
    /// Content/fields changed since the last generation: preview stays at the old code.
    dirty: bool,
}

impl Default for QrTemplateTool {
    fn default() -> Self {
        let mut tool = Self {
            template_name: String::new(),
            content: DEFAULT_CONTENT.to_owned(),
            values: HashMap::from([
                ("id".to_owned(), "123".to_owned()),
                ("name".to_owned(), "FeatherKit".to_owned()),
            ]),
            selected: None,
            ec: QrEcLevel::Medium,
            // Preview is 1:1 with this value, so keep the default in a comfortable range.
            size_px: 416,
            margin: 2,
            qr_image: None,
            bitmap: None,
            resolved: None,
            error: None,
            decoded: Vec::new(),
            decode_error: None,
            last_recorded: None,
            dirty: false,
        };
        let _ = tool.recompute(false);
        // The demo code is prefilled; do not write it into history on a plain launch.
        tool.last_recorded = tool.resolved.clone();
        tool
    }
}

impl QrTemplateTool {
    /// Native pixel side of the current QR, used to size the canvas so the preview
    /// card hugs the code without leaving wide side gutters.
    fn native_side(&self) -> f32 {
        self.qr_image
            .as_ref()
            .map(|img| img.size as f32)
            .unwrap_or(self.size_px as f32)
    }

    /// Right-column width: 2/5 of the content panes, floored so option controls
    /// never clip when the window shrinks, and capped to leave room for the canvas.
    fn steps_column_width(columns: f32) -> f32 {
        let ideal = columns * (1.0 - CANVAS_FRACTION);
        ideal.max(MIN_STEPS_W).min(columns - 180.0).max(180.0)
    }

    /// Width of a control on the right side of an option row, scaled to the step
    /// column so it shrinks with the window instead of overflowing the card.
    fn step_control_w(steps_w: f32, preferred: f32) -> f32 {
        (steps_w - 108.0).clamp(80.0, preferred)
    }

    /// Rebuilds the QR preview from the current inputs. Returns the resolved content and source
    /// template when it is a new generation that should be written to history.
    fn recompute(&mut self, record: bool) -> Option<(String, Option<String>)> {
        self.error = None;
        self.resolved = None;
        let filled = match featherkit_core::encode::qr_template::fill_template(
            &self.content,
            &self.values,
        ) {
            Ok(text) => text,
            Err(err) => {
                self.qr_image = None;
                self.bitmap = None;
                self.error = Some(err.to_string());
                return None;
            }
        };
        match generate_qr(&filled, self.ec, self.size_px, self.margin) {
            Ok(img) => {
                self.bitmap = cpui::Bitmap::from_rgba(img.size, img.size, img.rgba.clone());
                self.qr_image = Some(img);
                self.resolved = Some(filled.clone());
                if !record || self.last_recorded.as_deref() == Some(filled.as_str()) {
                    None
                } else {
                    Some((filled, self.selected.clone()))
                }
            }
            Err(err) => {
                self.qr_image = None;
                self.bitmap = None;
                self.error = Some(err.to_string());
                None
            }
        }
    }

    /// Loads a saved template into the editor and resets its field values.
    fn load_template(&mut self, tpl: &SavedQrTemplate) {
        self.content = tpl.content.clone();
        self.template_name = tpl.name.clone();
        self.selected = Some(tpl.name.clone());
        self.values.clear();
        self.dirty = true;
    }

    /// Loads a history record's resolved content back into the editor for regeneration.
    fn load_history(&mut self, entry: &SavedQrHistory) {
        self.content = entry.content.clone();
        self.values.clear();
        self.selected = entry.template_name.clone();
        self.error = None;
        self.last_recorded = Some(entry.content.clone());
        self.dirty = true;
    }

    /// Decodes QR codes from PNG bytes, updating the decode result / error state.
    fn decode_png(&mut self, png: &[u8]) {
        match decode_qr_from_png(png) {
            Ok(codes) if codes.is_empty() => {
                self.decoded.clear();
                self.decode_error = Some(msg("qrt-decode-none").to_string());
            }
            Ok(codes) => {
                self.decoded = codes;
                self.decode_error = None;
            }
            Err(err) => {
                self.decoded.clear();
                self.decode_error = Some(err.to_string());
            }
        }
    }

    // ---- Layout sections -------------------------------------------------

    /// A titled card that prefixes its body with a numbered step marker.
    fn step_card(
        ui: &mut Ui<'_>,
        number: u32,
        title: impl Display,
        body: impl FnOnce(&mut Ui<'_>),
    ) {
        ui.card().w_fill().children(|ui| {
            ui.column().w_fill().gap(12).children(|ui| {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.badge(number);
                    ui.text(title).font_medium();
                });
                body(ui);
            });
        });
    }

    /// QR preview with PNG export and copy actions. The card fills the left column
    /// (same width as the history card); the code is centered at its native size.
    fn preview_canvas_ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>, canvas_w: f32) {
        let native_side = self.native_side();
        ui.card().children(|ui| {
            ui.row().w_fill().items_center().gap(8).children(|ui| {
                w::block_title(ui, t!("qrt-preview"));
                if self.dirty {
                    ui.badge(t!("qrt-pending"));
                }
                ui.row().w_fill().children(|_| {});
                if let Some(ref content) = self.resolved
                    && ui
                        .button(t!("qrt-copy-content"))
                        .ghost()
                        .small()
                        .icon(IconName::Copy)
                        .clicked()
                {
                    ui.copy_text(content.as_str());
                    ui.toast(t!("common-copied")).success();
                }
            });
            if let Some(ref err) = self.error {
                ui.alert(err).title(t!("common-error")).danger();
            } else if let Some(ref bmp) = self.bitmap {
                ui.column().w_fill().gap(14).children(|ui| {
                    ui.column()
                        .w_fill()
                        .center()
                        .p(12)
                        .bg(cpui::Color::hex(0xffffff))
                        .rounded_md()
                        .children(|ui| {
                            // Keep 1:1 on wide screens but scale down to fit the canvas.
                            let frame_w = (canvas_w - 32.0 - 24.0 - 4.0).max(80.0);
                            let side = native_side.min(frame_w);
                            ui.image(bmp).size(side, side);
                        });
                    if self.qr_image.is_some()
                        && ui
                            .button(t!("qr-save-png"))
                            .primary()
                            .icon(IconName::Save)
                            .clicked()
                    {
                        let dialog = FileDialog::save_file()
                            .file_name("qrcode.png")
                            .filter("PNG Image", &["png"]);
                        ui.show_file_dialog(SAVE_KEY, dialog);
                    }
                });
            } else {
                ui.empty(t!("qr-empty")).icon(IconName::Smartphone);
            }
        });
    }

    /// One full-width card per generation. Template entries show the template title on the first
    /// line and the complete resolved text on the second; plain entries only show the text.
    fn history_strip_ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>, _canvas_w: f32) {
        let history: Vec<SavedQrHistory> = cx.settings.qr_history.clone();
        ui.card().w_fill().children(|ui| {
            ui.column().w_fill().gap(12).children(|ui| {
                ui.row().w_fill().items_center().gap(8).children(|ui| {
                    w::block_title(ui, t!("qrt-history"));
                    ui.row().w_fill().children(|_| {});
                    ui.badge(format!("{} / {}", history.len(), MAX_QR_HISTORY));
                    if ui
                        .button("")
                        .icon(IconName::Trash)
                        .icon_only()
                        .ghost()
                        .small()
                        .tooltip(t!("qrt-history-clear"))
                        .disabled(history.is_empty())
                        .clicked()
                    {
                        *cx.settings_action = Some(SettingsAction::ClearQrHistory);
                        self.last_recorded = self.resolved.clone();
                        ui.toast(t!("qrt-history-cleared")).success();
                    }
                });
                if history.is_empty() {
                    ui.text(t!("qrt-history-empty")).text_sm().muted();
                } else {
                    let hover_bg = theme::hover_bg(&ui.theme());
                    let card_bg = theme::tab_fill(&ui.theme());
                    ui.column().w_fill().gap(8).children(|ui| {
                        for entry in &history {
                            let mut remove = false;
                            let (_, resp) = ui
                                .column()
                                .w_fill()
                                .gap(4)
                                .p(10)
                                .bg(card_bg)
                                .rounded(theme::RADIUS_ROW)
                                .hover(|s| s.bg(hover_bg))
                                .children_with_response(|ui| {
                                    ui.row().w_fill().items_center().gap(6).children(|ui| {
                                        match &entry.template_name {
                                            Some(name) if !name.is_empty() => {
                                                ui.text(name.as_str()).font_medium();
                                            }
                                            _ => {
                                                ui.text(t!("qrt-history-plain").to_string())
                                                    .muted();
                                            }
                                        }
                                        ui.row().w_fill().children(|_| {});
                                        if ui
                                            .button("")
                                            .icon(IconName::Trash)
                                            .icon_only()
                                            .ghost()
                                            .small()
                                            .tooltip(t!("qrt-history-delete-row"))
                                            .clicked()
                                        {
                                            remove = true;
                                        }
                                    });
                                    ui.text(entry.content.as_str()).text_sm().w_fill();
                                });
                            if remove {
                                *cx.settings_action = Some(SettingsAction::DeleteQrHistory {
                                    name: entry.name.clone(),
                                });
                                ui.toast(t!("qrt-history-deleted")).success();
                            } else if resp.clicked() {
                                self.load_history(entry);
                            }
                        }
                    });
                }
            });
        });
    }

    /// Step 1 — searchable template selection and inspection.
    fn template_step_ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        let templates: Vec<SavedQrTemplate> = cx.settings.qr_templates.clone();
        let mut changed_selection = false;

        if templates.is_empty() {
            ui.text(t!("qrt-templates-empty")).text_sm().muted();
        } else {
            let opts: Vec<(Option<String>, String)> = templates
                .iter()
                .map(|tpl| (Some(tpl.name.clone()), tpl.name.clone()))
                .collect();
            if ui
                .combobox(&mut self.selected, &opts)
                .placeholder(t!("qrt-template-select-placeholder"))
                .w_fill()
                .changed()
            {
                changed_selection = true;
            }
            ui.text(t!("qrt-template-count", count = templates.len()))
                .text_sm()
                .muted();
            if let Some(ref name) = self.selected
                && let Some(tpl) = templates.iter().find(|t| &t.name == name)
            {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.column().w_fill().gap(2).children(|ui| {
                        ui.text(&tpl.content).text_sm().muted().truncate();
                    });
                    if ui
                        .button("")
                        .icon(IconName::Trash)
                        .icon_only()
                        .ghost()
                        .small()
                        .tooltip(t!("qrt-template-delete-row"))
                        .clicked()
                    {
                        *cx.settings_action = Some(SettingsAction::DeleteQrTemplate {
                            name: tpl.name.clone(),
                        });
                        self.selected = None;
                        ui.toast(t!("qrt-template-deleted")).success();
                    }
                });
            }
        }

        if changed_selection
            && let Some(ref name) = self.selected
            && let Some(tpl) = templates.iter().find(|t| &t.name == name)
        {
            self.load_template(tpl);
        }
    }

    /// Step 2 — template text, field values, and saving the current content as a template.
    fn content_step_ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>, steps_w: f32) {
        let spec = w::IoSpec::new("qr-template-content")
            .syntax_in(Language::QrTemplate)
            .allow_open(false)
            .allow_swap(false);
        if w::input_panel(ui, &spec, t!("qrt-content"), &mut self.content, 5) {
            self.values.clear();
            self.dirty = true;
        }
        ui.text(t!("qrt-content-hint")).text_sm().muted();

        let field_w = Self::step_control_w(steps_w, 180.0);
        let fields = featherkit_core::encode::qr_template::template_fields(&self.content);
        if !fields.is_empty() {
            let mut changed = false;
            ui.column().w_fill().gap(8).children(|ui| {
                w::group_caption(ui, t!("qrt-fields"));
                w::group(ui, |ui| {
                    for field in &fields {
                        let mut value = self.values.get(field).cloned().unwrap_or_default();
                        w::option_row(ui, IconName::Code, field.clone(), None::<&str>, |ui| {
                            if ui
                                .text_input(&mut value)
                                .placeholder(t!("qrt-field-placeholder"))
                                .w(field_w)
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        self.values.insert(field.clone(), value);
                    }
                });
            });
            if changed {
                self.dirty = true;
            }
        }

        // Saving lives here, at the bottom of the content step: the template content
        // is exactly what this step edits, so name + save belong alongside it.
        ui.separator();
        ui.column().w_fill().gap(6).children(|ui| {
            w::group_caption(ui, t!("qrt-template-save-caption"));
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.text_input(&mut self.template_name)
                    .placeholder(t!("qrt-template-name-placeholder"))
                    .w_fill();
                if ui
                    .button(t!("qrt-template-save"))
                    .primary()
                    .small()
                    .icon(IconName::Save)
                    .disabled(
                        self.template_name.trim().is_empty() || self.content.trim().is_empty(),
                    )
                    .clicked()
                {
                    let name = self.template_name.trim().to_owned();
                    *cx.settings_action = Some(SettingsAction::SaveQrTemplate {
                        name: name.clone(),
                        content: self.content.clone(),
                    });
                    self.selected = Some(name);
                    ui.toast(t!("qrt-template-saved")).success();
                }
            });
        });
    }

    /// Step 3 — generation options plus an explicit regenerate action.
    fn options_step_ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>, steps_w: f32) {
        let select_w = Self::step_control_w(steps_w, 150.0);
        let number_w = Self::step_control_w(steps_w, 100.0);
        let mut option_changed = false;
        ui.column().w_fill().gap(12).children(|ui| {
            w::group(ui, |ui| {
                w::option_row(ui, IconName::Shield, t!("qr-ec"), None::<&str>, |ui| {
                    let levels = [
                        (QrEcLevel::Low, t!("qr-ec-l")),
                        (QrEcLevel::Medium, t!("qr-ec-m")),
                        (QrEcLevel::Quartile, t!("qr-ec-q")),
                        (QrEcLevel::High, t!("qr-ec-h")),
                    ];
                    if ui.select(&mut self.ec, &levels).w(select_w).changed() {
                        option_changed = true;
                    }
                });
                w::option_row(ui, IconName::Expand, t!("qr-size"), None::<&str>, |ui| {
                    if ui
                        .slider(&mut self.size_px, 128..=480)
                        .step(32)
                        .w(select_w)
                        .changed()
                    {
                        option_changed = true;
                    }
                });
                w::option_row(ui, IconName::Format, t!("qr-margin"), None::<&str>, |ui| {
                    if ui
                        .number_input(&mut self.margin, 0..=8)
                        .w(number_w)
                        .changed()
                    {
                        option_changed = true;
                    }
                });
            });
            if option_changed {
                // Options affect only the preview; they never enter history by themselves.
                let _ = self.recompute(false);
                ui.request_repaint();
            }
            if ui.button(t!("qrt-generate")).primary().w_fill().clicked() {
                self.dirty = false;
                if let Some((content, template_name)) = self.recompute(true) {
                    self.last_recorded = Some(content.clone());
                    *cx.settings_action = Some(SettingsAction::SaveQrHistory {
                        name: content.clone(),
                        content,
                        template_name,
                    });
                }
                ui.toast(t!("qrt-generated")).success();
            }
        });
    }

    /// Step 4 — decode a screenshot from the clipboard or an image file.
    fn decode_step_ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        let open_key = ("qr-template", "open-image");
        if let Some(paths) = ui.file_dialog_result(open_key)
            && let Some(path) = paths.first()
        {
            match fs::read(path) {
                Ok(bytes) => self.decode_png(&bytes),
                Err(err) => {
                    self.decoded.clear();
                    self.decode_error = Some(err.to_string());
                }
            }
        }

        ui.column().w_fill().gap(10).children(|ui| {
            ui.text(t!("qrt-decode-hint")).text_sm().muted();
            ui.row().w_fill().gap(8).children(|ui| {
                if ui
                    .button(t!("qrt-decode-clipboard"))
                    .icon(IconName::Clipboard)
                    .clicked()
                {
                    match ui.clipboard_image() {
                        Some(image) => self.decode_png(image.png()),
                        None => {
                            self.decoded.clear();
                            self.decode_error = Some(msg("qrt-decode-clipboard-empty").to_string());
                        }
                    }
                }
                if ui
                    .button(t!("qrt-decode-open"))
                    .outline()
                    .icon(IconName::FileImage)
                    .clicked()
                {
                    ui.show_file_dialog(
                        open_key,
                        FileDialog::open_file().filter("Image", &["png", "jpg", "jpeg"]),
                    );
                }
            });
            if let Some(ref err) = self.decode_error {
                ui.alert(err).title(t!("common-error")).danger();
            }
            if !self.decoded.is_empty() {
                let theme = ui.theme();
                let hover_bg = theme::hover_bg(&theme);
                let dim = theme::text_dim(&theme);
                let decoded = self.decoded.clone();
                let rows = decoded.len().min(4);
                let h = rows as f32 * DECODE_ROW_H;
                ui.list(decoded.len())
                    .row_height(DECODE_ROW_H)
                    .h(h)
                    .show(|ui, i| {
                        let item = &decoded[i];
                        let (_, resp) = ui
                            .row()
                            .w_fill()
                            .h(DECODE_ROW_H)
                            .px(12)
                            .gap(10)
                            .items_center()
                            .bg(theme.surface.alpha(0.0))
                            .rounded(theme::RADIUS_ROW)
                            .hover(|s| s.bg(hover_bg))
                            .children_with_response(|ui| {
                                ui.icon(IconName::Smartphone).size(15).text_color(dim);
                                ui.text(&item.text).w_fill().truncate();
                                if ui
                                    .button("")
                                    .icon(IconName::Copy)
                                    .icon_only()
                                    .ghost()
                                    .small()
                                    .tooltip(t!("qrt-decode-copy"))
                                    .clicked()
                                {
                                    ui.copy_text(item.text.as_str());
                                    ui.toast(t!("common-copied")).success();
                                }
                                if ui
                                    .button("")
                                    .icon(IconName::Plus)
                                    .icon_only()
                                    .ghost()
                                    .small()
                                    .tooltip(t!("qrt-decode-new-tab"))
                                    .clicked()
                                {
                                    *cx.navigate_new =
                                        Some((ToolId::QrTemplate, item.text.clone()));
                                }
                            });
                        let _ = resp;
                    });
            }
        });
    }

    /// The four numbered step cards, rendered in a single column.
    fn steps_ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>, steps_w: f32) {
        let sw = steps_w;
        Self::step_card(ui, 1, t!("qrt-step-template"), |ui| {
            self.template_step_ui(ui, cx)
        });
        Self::step_card(ui, 2, t!("qrt-step-content"), |ui| {
            self.content_step_ui(ui, cx, sw)
        });
        Self::step_card(ui, 3, t!("qrt-step-options"), |ui| {
            self.options_step_ui(ui, cx, sw)
        });
        Self::step_card(ui, 4, t!("qrt-step-decode"), |ui| {
            self.decode_step_ui(ui, cx)
        });
    }
}

impl Tool for QrTemplateTool {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        // Handle PNG export chosen from the preview card.
        if let Some(paths) = ui.file_dialog_result(SAVE_KEY)
            && let Some(path) = paths.first()
            && let Some(ref img) = self.qr_image
        {
            match encode_rgba_png(img.size, img.size, &img.rgba)
                .map_err(|e| std::io::Error::other(e.to_string()))
                .and_then(|png_bytes| fs::write(path, png_bytes))
            {
                Ok(()) => {
                    ui.toast(t!("common-saved")).success();
                }
                Err(err) => {
                    ui.toast(t!("common-save-error"))
                        .danger()
                        .description(err.to_string());
                }
            }
        }

        // Two columns at a fixed 3:2 ratio. Use the shell-measured content-pane width:
        // tool-local width queries report the whole window (the sidebar is a sibling),
        // which either overflows the pane or, if the sidebar is subtracted here, starves
        // the right column and clips its controls.
        let columns = (cx.content_width - COLUMN_GAP).max(360.0);
        let steps_w = Self::steps_column_width(columns);
        let canvas_w = columns - steps_w;

        ui.row()
            .w_fill()
            .gap(COLUMN_GAP)
            .items_start()
            .children(|ui| {
                ui.column().w(canvas_w).gap(18).children(|ui| {
                    self.preview_canvas_ui(ui, cx, canvas_w);
                    self.history_strip_ui(ui, cx, canvas_w);
                });
                ui.column().w(steps_w).gap(14).children(|ui| {
                    self.steps_ui(ui, cx, steps_w);
                });
            });
    }

    fn receive(&mut self, text: &str) {
        self.content = text.to_owned();
        self.values.clear();
        self.selected = None;
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        self.resolved.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_is_written_only_on_explicit_generation() {
        let mut tool = QrTemplateTool::default();
        let initial = tool.resolved.clone();

        // Editing only marks the state pending; the preview keeps the previous code.
        tool.content = "https://example.com/changed".to_owned();
        tool.dirty = true;
        assert_eq!(tool.resolved, initial);

        let (content, template_name) = tool.recompute(true).expect("new generation");
        assert_eq!(content, "https://example.com/changed");
        assert_eq!(template_name, None);
        tool.last_recorded = Some(content);
        // Repeating the same generation does not duplicate the history entry.
        assert!(tool.recompute(true).is_none());

        tool.selected = Some("产品详情".to_owned());
        tool.content = "https://example.com/templated".to_owned();
        let (_, template_name) = tool.recompute(true).expect("templated generation");
        assert_eq!(template_name.as_deref(), Some("产品详情"));
    }

    #[test]
    fn size_option_rebuilds_image_at_a_visible_new_size() {
        let mut tool = QrTemplateTool::default();
        let initial = tool.qr_image.as_ref().expect("default code renders").size;

        tool.size_px = 160;
        let _ = tool.recompute(false);
        let small = tool.qr_image.as_ref().expect("small code renders").size;
        assert!(small < initial, "expected {small} < {initial}");

        tool.size_px = 480;
        let _ = tool.recompute(false);
        let large = tool.qr_image.as_ref().expect("large code renders").size;
        assert!(large > small, "expected {large} > {small}");
    }
}
