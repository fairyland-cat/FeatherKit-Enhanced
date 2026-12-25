//! Bidirectional JSON <-> TOML converter tool.

use cpui::{IconName, Ui, t};
use featherkit_core::convert::json_toml::{json_to_toml, toml_to_json};
use featherkit_core::format::json::JsonIndent;
use featherkit_core::highlight::Language;

use crate::registry::ToolId;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Direction {
    #[default]
    JsonToToml,
    TomlToJson,
}

impl Direction {
    fn flip(self) -> Self {
        match self {
            Self::JsonToToml => Self::TomlToJson,
            Self::TomlToJson => Self::JsonToToml,
        }
    }
}

/// UI state for the JSON <-> TOML converter.
#[derive(Default)]
pub struct JsonTomlTool {
    direction: Direction,
    json_indent: JsonIndent,
    input: String,
    output: String,
    error: Option<String>,
    dirty: bool,
}

impl JsonTomlTool {
    fn recompute(&mut self) {
        if self.input.trim().is_empty() {
            self.output.clear();
            self.error = None;
            return;
        }
        let res = match self.direction {
            Direction::JsonToToml => json_to_toml(&self.input),
            Direction::TomlToJson => toml_to_json(&self.input, self.json_indent),
        };
        match res {
            Ok(out) => {
                self.output = out;
                self.error = None;
            }
            Err(err) => {
                self.output.clear();
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for JsonTomlTool {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let dirs = [
                    (Direction::JsonToToml, t!("json-toml-j2t")),
                    (Direction::TomlToJson, t!("json-toml-t2j")),
                ];
                if ui.tabs(&mut this.direction, &dirs).changed() {
                    this.dirty = true;
                }
                if this.direction == Direction::TomlToJson {
                    w::inline_field(ui, IconName::Indent, t!("common-indent"), |ui| {
                        let indents = [
                            (JsonIndent::TwoSpaces, t!("common-indent-2")),
                            (JsonIndent::FourSpaces, t!("common-indent-4")),
                            (JsonIndent::Minify, t!("common-indent-minify")),
                        ];
                        if ui.select(&mut this.json_indent, &indents).w(130).changed() {
                            this.dirty = true;
                        }
                    });
                }
            },
            |ui, this| {
                let valid = !this.output.is_empty() && this.error.is_none();
                if this.direction == Direction::TomlToJson
                    && let Some(target) = w::send_to_menu(
                        ui,
                        &[
                            ToolId::JsonFormatter,
                            ToolId::JsonYaml,
                            ToolId::JsonToCode,
                            ToolId::JsonPath,
                        ],
                        valid,
                    )
                {
                    *cx.navigate = Some((target, this.output.clone()));
                }
            },
        );

        let (save_name, in_lang, out_lang) = match self.direction {
            Direction::JsonToToml => ("converted.toml", Language::Json, Language::Toml),
            Direction::TomlToJson => ("converted.json", Language::Toml, Language::Json),
        };
        let spec = w::IoSpec::new("json-toml")
            .save_name(save_name)
            .filter("JSON / TOML", &["json", "toml"])
            .syntax_in(in_lang)
            .syntax_out(out_lang)
            .stats(true)
            .validity(true);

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

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        let trimmed = text.trim_start();
        self.direction = if trimmed.starts_with('{') {
            Direction::JsonToToml
        } else {
            Direction::TomlToJson
        };
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
