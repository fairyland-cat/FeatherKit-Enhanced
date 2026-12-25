//! Bidirectional RFC 4180 CSV <-> JSON converter with native table preview.

use cpui::{IconName, TableColumn, Ui, t};
use featherkit_core::convert::csv_json::{
    CsvDelimiter, CsvOptions, CsvTable, csv_to_json, json_to_csv, parse_csv_table,
};
use featherkit_core::format::json::JsonIndent;
use featherkit_core::highlight::Language;

use crate::registry::ToolId;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

const MAX_PREVIEW_ROWS: usize = 200;
const MAX_PREVIEW_COLS: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Direction {
    #[default]
    CsvToJson,
    JsonToCsv,
}

impl Direction {
    fn flip(self) -> Self {
        match self {
            Self::CsvToJson => Self::JsonToCsv,
            Self::JsonToCsv => Self::CsvToJson,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ViewMode {
    #[default]
    Text,
    Table,
}

/// UI state for the CSV <-> JSON converter.
pub struct CsvJsonTool {
    direction: Direction,
    delimiter: CsvDelimiter,
    has_header: bool,
    infer_types: bool,
    view: ViewMode,
    input: String,
    output: String,
    table: CsvTable,
    error: Option<String>,
    dirty: bool,
}

impl Default for CsvJsonTool {
    fn default() -> Self {
        Self {
            direction: Direction::CsvToJson,
            delimiter: CsvDelimiter::Comma,
            has_header: true,
            infer_types: true,
            view: ViewMode::Text,
            input: String::new(),
            output: String::new(),
            table: CsvTable::default(),
            error: None,
            dirty: false,
        }
    }
}

impl CsvJsonTool {
    fn options(&self) -> CsvOptions {
        CsvOptions {
            delimiter: self.delimiter,
            has_header: self.has_header,
            infer_types: self.infer_types,
            indent: JsonIndent::TwoSpaces,
        }
    }

    fn recompute(&mut self) {
        if self.input.trim().is_empty() {
            self.output.clear();
            self.table = CsvTable::default();
            self.error = None;
            return;
        }
        let opts = self.options();
        match self.direction {
            Direction::CsvToJson => match csv_to_json(&self.input, opts) {
                Ok(out) => {
                    self.output = out;
                    self.table = parse_csv_table(&self.input, opts).unwrap_or_default();
                    self.error = None;
                }
                Err(err) => {
                    self.output.clear();
                    self.table = CsvTable::default();
                    self.error = Some(err.to_string());
                }
            },
            Direction::JsonToCsv => match json_to_csv(&self.input, opts) {
                Ok(out) => {
                    self.table = parse_csv_table(&out, opts).unwrap_or_default();
                    self.output = out;
                    self.error = None;
                }
                Err(err) => {
                    self.output.clear();
                    self.table = CsvTable::default();
                    self.error = Some(err.to_string());
                }
            },
        }
    }
}

impl Tool for CsvJsonTool {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let dirs = [
                    (Direction::CsvToJson, t!("csv-c2j")),
                    (Direction::JsonToCsv, t!("csv-j2c")),
                ];
                if ui.tabs(&mut this.direction, &dirs).changed() {
                    this.dirty = true;
                }
                w::inline_field(ui, IconName::Table, t!("csv-delimiter"), |ui| {
                    let delims = [
                        (CsvDelimiter::Comma, t!("csv-delim-comma")),
                        (CsvDelimiter::Semicolon, t!("csv-delim-semicolon")),
                        (CsvDelimiter::Tab, t!("csv-delim-tab")),
                        (CsvDelimiter::Pipe, t!("csv-delim-pipe")),
                    ];
                    if ui.select(&mut this.delimiter, &delims).w(135).changed() {
                        this.dirty = true;
                    }
                });
                if ui
                    .toggle(&mut this.has_header, t!("csv-header"))
                    .outline()
                    .tooltip(t!("csv-header-desc"))
                    .changed()
                {
                    this.dirty = true;
                }
                if this.direction == Direction::CsvToJson
                    && ui
                        .toggle(&mut this.infer_types, t!("csv-infer"))
                        .outline()
                        .tooltip(t!("csv-infer-desc"))
                        .changed()
                {
                    this.dirty = true;
                }
            },
            |ui, this| {
                let views = [
                    (ViewMode::Text, t!("csv-view-text")),
                    (ViewMode::Table, t!("csv-view-table")),
                ];
                ui.tabs(&mut this.view, &views);
                let valid = !this.output.is_empty() && this.error.is_none();
                if this.direction == Direction::CsvToJson
                    && let Some(target) = w::send_to_menu(
                        ui,
                        &[ToolId::JsonFormatter, ToolId::JsonPath, ToolId::JsonToCode],
                        valid,
                    )
                {
                    *cx.navigate = Some((target, this.output.clone()));
                }
            },
        );

        let (save_name, in_lang, out_lang) = match self.direction {
            Direction::CsvToJson => ("converted.json", Language::Csv, Language::Json),
            Direction::JsonToCsv => ("converted.csv", Language::Json, Language::Csv),
        };
        let spec = w::IoSpec::new("csv-json")
            .save_name(save_name)
            .filter("CSV / JSON", &["csv", "tsv", "json"])
            .syntax_in(in_lang)
            .syntax_out(out_lang)
            .stats(true)
            .validity(true);

        match self.view {
            ViewMode::Text => {
                let ev = w::io_split(
                    ui,
                    spec,
                    &mut self.input,
                    &self.output,
                    self.error.as_deref(),
                );
                if ev.input_changed {
                    self.dirty = true;
                }
                if ev.swap {
                    std::mem::swap(&mut self.input, &mut self.output);
                    self.direction = self.direction.flip();
                    self.dirty = true;
                }
            }
            ViewMode::Table => {
                if w::input_panel(ui, &spec, t!("common-input"), &mut self.input, 7) {
                    self.dirty = true;
                }
                if let Some(ref err) = self.error {
                    ui.alert(err).title(t!("common-error")).danger();
                } else if self.table.headers.is_empty() {
                    let panel_bg = crate::theme::group_bg(&ui.theme());
                    ui.column()
                        .w_fill()
                        .h(180)
                        .center()
                        .bg(panel_bg)
                        .rounded(crate::theme::RADIUS_PANEL)
                        .children(|ui| {
                            ui.empty(t!("csv-table-empty")).icon(IconName::Table);
                        });
                } else {
                    let shown_cols = self.table.headers.len().min(MAX_PREVIEW_COLS);
                    let shown_rows = self.table.rows.len().min(MAX_PREVIEW_ROWS);
                    if self.table.rows.len() > shown_rows || self.table.headers.len() > shown_cols {
                        ui.text(t!(
                            "csv-table-truncated",
                            rows = shown_rows,
                            cols = shown_cols
                        ))
                        .text_sm()
                        .muted();
                    }
                    let cols: Vec<TableColumn<'_>> = self.table.headers[..shown_cols]
                        .iter()
                        .map(|h| TableColumn::new(h).w_fill())
                        .collect();
                    let table_h = (shown_rows as f32 * 30.0 + 36.0).clamp(120.0, 380.0);
                    ui.table(&cols, shown_rows).h(table_h).show(|row, i| {
                        let cells = &self.table.rows[i];
                        for cell in cells.iter().take(shown_cols) {
                            row.text(cell).mono();
                        }
                    });
                }
            }
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        let trimmed = text.trim_start();
        if trimmed.starts_with('[') {
            self.direction = Direction::JsonToCsv;
        } else {
            self.direction = Direction::CsvToJson;
            if trimmed.contains('\t') && !trimmed.contains(',') {
                self.delimiter = CsvDelimiter::Tab;
            }
        }
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
