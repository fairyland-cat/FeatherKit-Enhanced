//! URL Encoder / Decoder with structured URL & query parameter inspector.

use cpui::{IconName, TableColumn, Ui, t};
use featherkit_core::encode::url::{ParsedUrl, UrlMode, decode_url, encode_url, parse_url};
use featherkit_core::highlight::Language;

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Direction {
    #[default]
    Encode,
    Decode,
}

impl Direction {
    fn flip(self) -> Self {
        match self {
            Self::Encode => Self::Decode,
            Self::Decode => Self::Encode,
        }
    }
}

/// UI state for the URL tool.
#[derive(Default)]
pub struct UrlTool {
    direction: Direction,
    mode: UrlMode,
    input: String,
    output: String,
    parsed: Option<ParsedUrl>,
    error: Option<String>,
    dirty: bool,
}

impl UrlTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.input.is_empty() {
            self.output.clear();
            self.parsed = None;
            return;
        }
        match self.direction {
            Direction::Encode => {
                self.output = encode_url(&self.input, self.mode);
            }
            Direction::Decode => match decode_url(&self.input, self.mode) {
                Ok(out) => self.output = out,
                Err(err) => {
                    self.output.clear();
                    self.error = Some(err.to_string());
                }
            },
        }
        self.parsed = parse_url(&self.input).or_else(|| parse_url(&self.output));
    }
}

impl Tool for UrlTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let dirs = [
                    (Direction::Encode, t!("common-encode")),
                    (Direction::Decode, t!("common-decode")),
                ];
                if ui.tabs(&mut this.direction, &dirs).changed() {
                    this.dirty = true;
                }
                w::inline_field(ui, IconName::Link, t!("common-mode"), |ui| {
                    let modes = [
                        (UrlMode::Component, t!("url-mode-component")),
                        (UrlMode::FullUri, t!("url-mode-full")),
                        (UrlMode::Form, t!("url-mode-form")),
                    ];
                    if ui.select(&mut this.mode, &modes).w(280).changed() {
                        this.dirty = true;
                    }
                });
            },
            |_, _| {},
        );

        let spec = w::IoSpec::new("url")
            .save_name("url.txt")
            .syntax(Language::Url)
            .stats(true);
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

        if let Some(ref parsed) = self.parsed {
            w::section(ui, t!("url-parsed-title"), |ui| {
                let mut rows: Vec<(&str, String)> = vec![
                    ("Scheme", parsed.scheme.clone()),
                    ("Host", parsed.host.clone()),
                    ("Path", parsed.path.clone()),
                ];
                if let Some(port) = parsed.port {
                    rows.push(("Port", port.to_string()));
                }
                if let Some(ref frag) = parsed.fragment {
                    rows.push(("Fragment", frag.clone()));
                }
                let col_part = t!("url-part").to_string();
                let col_val = t!("url-value").to_string();
                let cols = [
                    TableColumn::new(&col_part).w(140),
                    TableColumn::new(&col_val).w_fill(),
                ];
                let table_h = (rows.len() as f32 * 30.0 + 36.0).min(200.0);
                ui.table(&cols, rows.len()).h(table_h).show(|row, i| {
                    row.text(rows[i].0);
                    row.text(&rows[i].1).mono();
                });
            });

            if !parsed.query_params.is_empty() {
                w::section(ui, t!("url-query-params"), |ui| {
                    let col_k = t!("url-param-key").to_string();
                    let col_v = t!("url-param-value").to_string();
                    let cols = [
                        TableColumn::new(&col_k).w(200),
                        TableColumn::new(&col_v).w_fill(),
                    ];
                    let table_h = (parsed.query_params.len() as f32 * 30.0 + 36.0).min(220.0);
                    ui.table(&cols, parsed.query_params.len())
                        .h(table_h)
                        .show(|row, i| {
                            row.text(&parsed.query_params[i].0).mono();
                            row.text(&parsed.query_params[i].1).mono();
                        });
                });
            }
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.direction = Direction::Decode;
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
