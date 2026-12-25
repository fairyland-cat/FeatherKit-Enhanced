//! JSON to typed code generator UI (TypeScript, Rust, Go, Python).

use cpui::{IconName, Ui, t};
use featherkit_core::generate::json_to_code::{CodeLanguage, JsonToCodeOptions, generate_code};
use featherkit_core::highlight::Language;

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the JSON -> Code Types tool.
pub struct JsonToCodeTool {
    language: CodeLanguage,
    root_name: String,
    all_optional: bool,
    input: String,
    output: String,
    error: Option<String>,
    dirty: bool,
}

impl Default for JsonToCodeTool {
    fn default() -> Self {
        let mut tool = Self {
            language: CodeLanguage::TypeScript,
            root_name: "Root".to_owned(),
            all_optional: false,
            input: "{\n  \"id\": 1,\n  \"name\": \"FeatherKit\",\n  \"offline\": true,\n  \"tags\": [\"rust\", \"cpui\"]\n}".to_owned(),
            output: String::new(),
            error: None,
            dirty: false,
        };
        tool.recompute();
        tool
    }
}

impl JsonToCodeTool {
    fn recompute(&mut self) {
        if self.input.trim().is_empty() {
            self.output.clear();
            self.error = None;
            return;
        }
        let opts = JsonToCodeOptions {
            language: self.language,
            root_name: self.root_name.clone(),
            all_optional: self.all_optional,
        };
        match generate_code(&self.input, &opts) {
            Ok(code) => {
                self.output = code;
                self.error = None;
            }
            Err(err) => {
                self.output.clear();
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for JsonToCodeTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let langs = [
                    (CodeLanguage::TypeScript, "TypeScript"),
                    (CodeLanguage::Rust, "Rust"),
                    (CodeLanguage::Go, "Go"),
                    (CodeLanguage::Python, "Python"),
                ];
                if ui.tabs(&mut this.language, &langs).changed() {
                    this.dirty = true;
                }
                w::inline_field(ui, IconName::Code, t!("jcode-root"), |ui| {
                    if ui
                        .text_input(&mut this.root_name)
                        .placeholder("Root")
                        .w(120)
                        .changed()
                    {
                        this.dirty = true;
                    }
                });
                if ui
                    .toggle(&mut this.all_optional, t!("jcode-all-opt"))
                    .outline()
                    .tooltip(t!("jcode-all-opt-desc"))
                    .changed()
                {
                    this.dirty = true;
                }
            },
            |_, _| {},
        );

        let save_name = match self.language {
            CodeLanguage::TypeScript => "types.ts",
            CodeLanguage::Rust => "types.rs",
            CodeLanguage::Go => "types.go",
            CodeLanguage::Python => "types.py",
        };
        let out_lang = match self.language {
            CodeLanguage::TypeScript => Language::TypeScript,
            CodeLanguage::Rust => Language::Rust,
            CodeLanguage::Go => Language::Go,
            CodeLanguage::Python => Language::Python,
        };
        let spec = w::IoSpec::new("json-to-code")
            .save_name(save_name)
            .filter("JSON", &["json"])
            .syntax_in(Language::Json)
            .syntax_out(out_lang)
            .allow_swap(false)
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
