//! GET Query Parameters → JSON converter tool.

use cpui::{Ui, t};
use featherkit_core::convert::query_json::{QueryInputMode, QueryToJsonOptions, query_to_json};
use featherkit_core::highlight::Language;

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Query → JSON converter.
#[derive(Default)]
pub struct QueryToJsonTool {
    mode: QueryInputMode,
    input: String,
    output: String,
    error: Option<String>,
    dirty: bool,
}

impl QueryToJsonTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.input.trim().is_empty() {
            self.output.clear();
            return;
        }
        match query_to_json(&self.input, &QueryToJsonOptions { mode: self.mode }) {
            Ok(out) => {
                self.output = out;
            }
            Err(err) => {
                self.output.clear();
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for QueryToJsonTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let modes = [
                    (QueryInputMode::Auto, t!("queryjson-mode-auto")),
                    (QueryInputMode::FullUrl, t!("queryjson-mode-url")),
                    (QueryInputMode::RawQuery, t!("queryjson-mode-raw")),
                ];
                if ui.tabs(&mut this.mode, &modes).changed() {
                    this.dirty = true;
                }
            },
            |_ui, _this| {},
        );

        let spec = w::IoSpec::new("query-to-json")
            .save_name("query.json")
            .filter("JSON", &["json"])
            .syntax_in(Language::Query)
            .syntax_out(Language::Json)
            .allow_swap(false)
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

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
