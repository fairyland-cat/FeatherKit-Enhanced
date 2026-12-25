//! RFC 9535 JSONPath Tester tool, with live path suggestions from the JSON structure.

use cpui::{IconName, Ui, t};
use featherkit_core::highlight::{Language, tokenize};
use featherkit_core::testers::jsonpath::{PathSuggestion, query_jsonpath, suggest_paths};

use crate::theme;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// Row height of a suggestion entry.
const SUGGEST_ROW_H: f32 = 24.0;
/// Maximum number of suggestion rows drawn at once (the list itself scrolls).
const SUGGEST_VISIBLE_ROWS: usize = 6;
/// Maximum number of suggestions computed.
const SUGGEST_LIMIT: usize = 100;

/// UI state for the JSONPath Tester tool.
pub struct JsonPathTool {
    query: String,
    json_input: String,
    output: String,
    match_count: usize,
    error: Option<String>,
    suggestions: Vec<PathSuggestion>,
    expand_arrays: bool,
    dirty: bool,
}

impl Default for JsonPathTool {
    fn default() -> Self {
        let mut tool = Self {
            query: "$.store.book[*].author".to_owned(),
            json_input: "{\n  \"store\": {\n    \"book\": [\n      { \"author\": \"Ada Lovelace\", \"price\": 12 },\n      { \"author\": \"Grace Hopper\", \"price\": 18 }\n    ]\n  }\n}".to_owned(),
            output: String::new(),
            match_count: 0,
            error: None,
            suggestions: Vec::new(),
            expand_arrays: false,
            dirty: false,
        };
        tool.recompute();
        tool
    }
}

impl JsonPathTool {
    fn recompute(&mut self) {
        // Suggestions are derived from the JSON structure and filtered by the current query.
        self.suggestions = suggest_paths(
            &self.json_input,
            &self.query,
            SUGGEST_LIMIT,
            self.expand_arrays,
        )
        .unwrap_or_default();

        self.error = None;
        match query_jsonpath(&self.json_input, &self.query) {
            Ok(res) => {
                self.output = res.formatted_json;
                self.match_count = res.match_count;
            }
            Err(err) => {
                self.output.clear();
                self.match_count = 0;
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for JsonPathTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        let mut picked: Option<String> = None;
        let suggestions = self.suggestions.clone();

        w::section(ui, t!("jpath-query"), |ui| {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                let (palette, tokens) = if w::syntax_highlight_enabled() {
                    let p = theme::syntax_palette(&ui.theme());
                    (Some(p), tokenize(&self.query, Language::JsonPath))
                } else {
                    (None, Vec::new())
                };
                let mut input = ui
                    .text_input(&mut self.query)
                    .placeholder(t!("jpath-query-placeholder"))
                    .clearable()
                    .w_fill();
                if let Some(palette) = palette {
                    for tok in tokens.into_iter().take(200) {
                        input = input.highlight(tok.range, palette.background(tok.kind));
                    }
                }
                if input.changed() {
                    self.dirty = true;
                }
                if self.error.is_none() && !self.query.trim().is_empty() {
                    if self.match_count > 0 {
                        ui.badge(t!("jpath-matches", count = self.match_count))
                            .success()
                            .icon(IconName::Check);
                    } else {
                        ui.badge(t!("jpath-matches", count = 0usize));
                    }
                }
            });

            if ui
                .switch(&mut self.expand_arrays, t!("jpath-suggest-expand"))
                .changed()
            {
                self.dirty = true;
            }
        });

        if suggestions.is_empty() {
            if !self.json_input.trim().is_empty() && self.error.is_none() {
                ui.text(t!("jpath-suggest-empty")).text_sm().muted();
            }
        } else {
            let t = ui.theme();
            let hover_bg = theme::hover_bg(&t);
            let dim = theme::text_dim(&t);
            ui.column().w_fill().gap(4).children(|ui| {
                w::block_title(ui, t!("jpath-suggest-title"));
                let rows = suggestions.len().min(SUGGEST_VISIBLE_ROWS);
                let h = rows as f32 * SUGGEST_ROW_H;
                ui.list(suggestions.len())
                    .row_height(SUGGEST_ROW_H)
                    .h(h)
                    .show(|ui, i| {
                        let item = &suggestions[i];
                        let (_, resp) = ui
                            .row()
                            .w_fill()
                            .h(SUGGEST_ROW_H)
                            .px(10)
                            .gap(8)
                            .items_center()
                            .bg(t.surface.alpha(0.0))
                            .rounded(theme::RADIUS_PANEL)
                            .hover(|s| s.bg(hover_bg))
                            .children_with_response(|ui| {
                                ui.icon(if item.is_leaf {
                                    IconName::FileCode
                                } else {
                                    IconName::Braces
                                })
                                .size(14)
                                .text_color(dim);
                                ui.text(&item.path).mono().text_sm().truncate();
                            });
                        if resp.clicked() {
                            picked = Some(item.path.clone());
                        }
                    });
            });
        }

        let spec = w::IoSpec::new("json-path")
            .save_name("jsonpath-result.json")
            .filter("JSON", &["json"])
            .syntax_in(Language::Json)
            .syntax_out(Language::Json)
            .allow_swap(false)
            .stats(true);
        let ev = w::io_split(
            ui,
            spec,
            &mut self.json_input,
            &self.output,
            self.error.as_deref(),
        );
        if ev.input_changed {
            self.dirty = true;
        }

        if let Some(path) = picked {
            self.query = path;
            self.dirty = true;
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.json_input = text.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
