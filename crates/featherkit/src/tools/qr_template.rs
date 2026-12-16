//! Offline QR template tool: decode screenshots, save `{{field}}` templates, fill fields,
//! generate codes, and keep an automatically recorded history for one-click regeneration.
//!
//! Layout ("preview canvas"): a large live preview plus a thumbnail history strip on the
//! left, and a numbered step column (template / content / options / decode) on the right.

use std::collections::HashMap;
use std::fmt::Display;
use std::fs;
use std::time::{Duration, Instant};

use cpui::{FileDialog, IconName, Ui, t};
use featherkit_core::encode::qr::{QrEcLevel, QrImage, encode_rgba_png, generate_qr};
use featherkit_core::encode::qr_decode::{DecodedQr, decode_qr_from_png};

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
/// Width of one history thumbnail card.
const HIST_CARD_W: f32 = 150.0;
/// Side length of a history thumbnail image.
const THUMB_SIDE: f32 = 40.0;
/// Height of one decoded-result row.
const DECODE_ROW_H: f32 = 38.0;
/// Quiet period after the last edit before the generated content enters history.
const RECORD_DELAY: Duration = Duration::from_millis(700);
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
    /// Cached small QR thumbnails for history records, keyed by content.
    thumb_cache: HashMap<String, Option<cpui::Bitmap>>,
    /// Last content written (or scheduled) into history; avoids duplicate records.
    last_recorded: Option<String>,
    /// Content waiting for the debounce window before being recorded.
    pending_record: Option<String>,
    /// Moment at which `pending_record` was set.
    settled_at: Option<Instant>,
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
            thumb_cache: HashMap::new(),
            last_recorded: None,
            pending_record: None,
            settled_at: None,
            dirty: false,
        };
        tool.recompute();
        // The demo code is prefilled; do not write it into history on a plain launch.
        tool.last_recorded = tool.resolved.clone();
        tool.pending_record = None;
        tool.settled_at = None;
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

    fn recompute(&mut self) {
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
                self.pending_record = None;
                self.settled_at = None;
                self.error = Some(err.to_string());
                return;
            }
        };
        match generate_qr(&filled, self.ec, self.size_px, self.margin) {
            Ok(img) => {
                self.bitmap = cpui::Bitmap::from_rgba(img.size, img.size, img.rgba.clone());
                self.qr_image = Some(img);
                self.resolved = Some(filled.clone());
                if self.last_recorded.as_deref() != Some(filled.as_str()) {
                    self.pending_record = Some(filled);
                    self.settled_at = Some(Instant::now());
                }
            }
            Err(err) => {
                self.qr_image = None;
                self.bitmap = None;
                self.pending_record = None;
                self.settled_at = None;
                self.error = Some(err.to_string());
            }
        }
    }

    /// Writes a settled generation into the persistent history once the quiet period elapsed.
    fn flush_record(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        let (Some(content), Some(at)) = (self.pending_record.clone(), self.settled_at) else {
            return;
        };
        let elapsed = at.elapsed();
        if elapsed < RECORD_DELAY {
            ui.request_repaint_after(RECORD_DELAY - elapsed);
            return;
        }
        // Never overwrite an explicit user action (template save/delete, clear history).
        if cx.settings_action.is_some() {
            ui.request_repaint_after(Duration::from_millis(100));
            return;
        }
        // Use the full content as the record key so long texts with a common prefix
        // never collapse into one entry; the label is derived only for display.
        *cx.settings_action = Some(SettingsAction::SaveQrHistory {
            name: content.clone(),
            content: content.clone(),
        });
        self.last_recorded = Some(content);
        self.pending_record = None;
        self.settled_at = None;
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
        self.selected = None;
        self.error = None;
        self.last_recorded = Some(entry.content.clone());
        self.pending_record = None;
        self.settled_at = None;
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

    /// Returns a cached thumbnail bitmap for a history record, generating it on first use.
    fn thumb_for(&mut self, content: &str) -> Option<cpui::Bitmap> {
        if self.thumb_cache.len() > 24 {
            self.thumb_cache.clear();
        }
        if !self.thumb_cache.contains_key(content) {
            let bitmap = generate_qr(content, QrEcLevel::Medium, 88, 2)
                .ok()
                .and_then(|img| cpui::Bitmap::from_rgba(img.size, img.size, img.rgba.clone()));
            self.thumb_cache.insert(content.to_owned(), bitmap);
        }
        self.thumb_cache.get(content).cloned().flatten()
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

    /// Horizontal strip of generation-history thumbnails; each opens on click.
    fn history_strip_ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>, canvas_w: f32) {
        let history: Vec<SavedQrHistory> = cx.settings.qr_history.clone();
        // Three thumbnails per row, sized to the left canvas so the strip never
        // pushes the column wider than its 3/5 share.
        let hist_card_w = ((canvas_w - 32.0 - 20.0) / 3.0).max(96.0).min(HIST_CARD_W);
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
                        self.pending_record = None;
                        self.settled_at = None;
                        ui.toast(t!("qrt-history-cleared")).success();
                    }
                });
                if history.is_empty() {
                    ui.text(t!("qrt-history-empty")).text_sm().muted();
                } else {
                    let hover_bg = theme::hover_bg(&ui.theme());
                    let card_bg = theme::tab_fill(&ui.theme());
                    ui.flow().w_fill().gap(10).children(|ui| {
                        for entry in &history {
                            let thumb = self.thumb_for(&entry.content);
                            let mut remove = false;
                            let (_, resp) = ui
                                .column()
                                .w(hist_card_w)
                                .gap(6)
                                .p(8)
                                .bg(card_bg)
                                .rounded(theme::RADIUS_ROW)
                                .hover(|s| s.bg(hover_bg))
                                .children_with_response(|ui| {
                                    ui.row().w_fill().items_center().gap(6).children(|ui| {
                                        if let Some(ref bmp) = thumb {
                                            ui.column()
                                                .p(3)
                                                .bg(cpui::Color::hex(0xffffff))
                                                .rounded_md()
                                                .children(|ui| {
                                                    ui.image(bmp).size(THUMB_SIDE, THUMB_SIDE);
                                                });
                                        } else {
                                            ui.icon(IconName::Smartphone).size(24);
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
                                    ui.text(record_label(&entry.name)).text_sm().truncate();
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
    fn options_step_ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>, steps_w: f32) {
        let select_w = Self::step_control_w(steps_w, 150.0);
        let number_w = Self::step_control_w(steps_w, 100.0);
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
                        self.dirty = true;
                    }
                });
                w::option_row(ui, IconName::Expand, t!("qr-size"), None::<&str>, |ui| {
                    if ui
                        .slider(&mut self.size_px, 128..=480)
                        .step(32)
                        .w(select_w)
                        .changed()
                    {
                        self.dirty = true;
                    }
                });
                w::option_row(ui, IconName::Format, t!("qr-margin"), None::<&str>, |ui| {
                    if ui
                        .number_input(&mut self.margin, 0..=8)
                        .w(number_w)
                        .changed()
                    {
                        self.dirty = true;
                    }
                });
            });
            if ui.button(t!("qrt-generate")).primary().w_fill().clicked() {
                self.dirty = true;
            }
        });
    }

    /// Step 4 — decode a screenshot from the clipboard or an image file.
    fn decode_step_ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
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
                                ui.text(&item.text).truncate();
                            });
                        if resp.clicked() {
                            self.content = item.text.clone();
                            self.values.clear();
                            self.selected = None;
                            self.dirty = true;
                            ui.toast(t!("qrt-decode-applied")).success();
                        }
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

/// Short, single-line label for an automatically recorded generation.
fn record_label(content: &str) -> String {
    let flat = content.split_whitespace().collect::<Vec<_>>().join(" ");
    let count = flat.chars().count();
    let mut label: String = flat.chars().take(28).collect();
    if count > 28 {
        label.push('…');
    }
    if label.is_empty() {
        label.push_str("QR");
    }
    label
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

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
        self.flush_record(ui, cx);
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
    fn record_label_is_single_line_and_bounded() {
        assert_eq!(record_label("  a\n b \t c "), "a b c");
        let long = "x".repeat(80);
        let label = record_label(&long);
        assert_eq!(label.chars().count(), 29);
        assert!(label.ends_with('…'));
        assert_eq!(record_label("  "), "QR");
    }

    #[test]
    fn size_option_rebuilds_image_at_a_visible_new_size() {
        let mut tool = QrTemplateTool::default();
        let initial = tool.qr_image.as_ref().expect("default code renders").size;

        tool.size_px = 160;
        tool.recompute();
        let small = tool.qr_image.as_ref().expect("small code renders").size;
        assert!(small < initial, "expected {small} < {initial}");

        tool.size_px = 480;
        tool.recompute();
        let large = tool.qr_image.as_ref().expect("large code renders").size;
        assert!(large > small, "expected {large} > {small}");
    }
}
