//! Bidirectional JSON <-> YAML converter tool.

use cpui::{IconName, Ui, t};
use featherkit_core::convert::json_yaml::{json_to_yaml, yaml_to_json};
use featherkit_core::format::json::JsonIndent;
use featherkit_core::highlight::Language;

use crate::registry::ToolId;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

const LARGE_INPUT_THRESHOLD: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Direction {
    #[default]
    JsonToYaml,
    YamlToJson,
}

impl Direction {
    fn flip(self) -> Self {
        match self {
            Self::JsonToYaml => Self::YamlToJson,
            Self::YamlToJson => Self::JsonToYaml,
        }
    }
}

/// UI state for the JSON <-> YAML converter.
#[derive(Default)]
pub struct JsonYamlTool {
    direction: Direction,
    json_indent: JsonIndent,
    input: String,
    output: String,
    error: Option<String>,
    dirty: bool,
    job: w::Job<Result<String, String>>,
}

impl JsonYamlTool {
    fn run_convert(input: &str, dir: Direction, indent: JsonIndent) -> Result<String, String> {
        match dir {
            Direction::JsonToYaml => json_to_yaml(input).map_err(|e| e.to_string()),
            Direction::YamlToJson => yaml_to_json(input, indent).map_err(|e| e.to_string()),
        }
    }

    fn recompute(&mut self, ui: &Ui<'_>) {
        if self.input.trim().is_empty() {
            self.job.cancel();
            self.output.clear();
            self.error = None;
            return;
        }
        let dir = self.direction;
        let indent = self.json_indent;
        if self.input.len() > LARGE_INPUT_THRESHOLD {
            let input = self.input.clone();
            self.job
                .spawn(ui, move || Self::run_convert(&input, dir, indent));
        } else {
            self.job.cancel();
            match Self::run_convert(&self.input, dir, indent) {
                Ok(out) => {
                    self.output = out;
                    self.error = None;
                }
                Err(err) => {
                    self.output.clear();
                    self.error = Some(err);
                }
            }
        }
    }
}

impl Tool for JsonYamlTool {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        if let Some(res) = self.job.poll() {
            match res {
                Ok(out) => {
                    self.output = out;
                    self.error = None;
                }
                Err(err) => {
                    self.output.clear();
                    self.error = Some(err);
                }
            }
        }

        w::toolbar(
            ui,
            self,
            |ui, this| {
                let dirs = [
                    (Direction::JsonToYaml, t!("json-yaml-j2y")),
                    (Direction::YamlToJson, t!("json-yaml-y2j")),
                ];
                if ui.tabs(&mut this.direction, &dirs).changed() {
                    this.dirty = true;
                }
                if this.direction == Direction::YamlToJson {
                    w::inline_field(ui, IconName::Indent, t!("json-yaml-json-indent"), |ui| {
                        let indents = [
                            (JsonIndent::TwoSpaces, t!("common-indent-2")),
                            (JsonIndent::FourSpaces, t!("common-indent-4")),
                        ];
                        if ui.select(&mut this.json_indent, &indents).w(130).changed() {
                            this.dirty = true;
                        }
                    });
                }
            },
            |ui, this| {
                if this.job.running() {
                    ui.spinner();
                }
                let valid_json = !this.output.is_empty() && this.error.is_none();
                if this.direction == Direction::YamlToJson
                    && let Some(target) = w::send_to_menu(
                        ui,
                        &[
                            ToolId::JsonFormatter,
                            ToolId::JsonToml,
                            ToolId::JsonToCode,
                            ToolId::JsonPath,
                        ],
                        valid_json,
                    )
                {
                    *cx.navigate = Some((target, this.output.clone()));
                }
            },
        );

        let (save_name, in_lang, out_lang) = match self.direction {
            Direction::JsonToYaml => ("converted.yaml", Language::Json, Language::Yaml),
            Direction::YamlToJson => ("converted.json", Language::Yaml, Language::Json),
        };
        let spec = w::IoSpec::new("json-yaml")
            .save_name(save_name)
            .filter("JSON / YAML", &["json", "yaml", "yml"])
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
            self.recompute(ui);
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        let trimmed = text.trim_start();
        self.direction = if trimmed.starts_with('{') || trimmed.starts_with('[') {
            Direction::JsonToYaml
        } else {
            Direction::YamlToJson
        };
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
