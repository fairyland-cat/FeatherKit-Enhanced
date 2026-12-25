//! HTML Entity Encoder / Decoder tool.

use cpui::{IconName, Ui, t};
use featherkit_core::encode::html::{HtmlScope, decode_html, encode_html};
use featherkit_core::highlight::Language;

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Encode,
    Decode,
}

impl Mode {
    fn flip(self) -> Self {
        match self {
            Self::Encode => Self::Decode,
            Self::Decode => Self::Encode,
        }
    }
}

/// UI state for the HTML Entities tool.
#[derive(Default)]
pub struct HtmlTool {
    mode: Mode,
    scope: HtmlScope,
    input: String,
    output: String,
    dirty: bool,
}

impl HtmlTool {
    fn recompute(&mut self) {
        if self.input.is_empty() {
            self.output.clear();
            return;
        }
        self.output = match self.mode {
            Mode::Encode => encode_html(&self.input, self.scope),
            Mode::Decode => decode_html(&self.input),
        };
    }
}

impl Tool for HtmlTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let modes = [
                    (Mode::Encode, t!("common-encode")),
                    (Mode::Decode, t!("common-decode")),
                ];
                if ui.tabs(&mut this.mode, &modes).changed() {
                    this.dirty = true;
                }
                if this.mode == Mode::Encode {
                    w::inline_field(ui, IconName::AngleBrackets, t!("html-scope"), |ui| {
                        let scopes = [
                            (HtmlScope::SpecialOnly, t!("html-scope-special")),
                            (HtmlScope::AllNonAscii, t!("html-scope-non-ascii")),
                        ];
                        if ui.select(&mut this.scope, &scopes).w(240).changed() {
                            this.dirty = true;
                        }
                    });
                }
            },
            |_, _| {},
        );

        let spec = w::IoSpec::new("html")
            .save_name("output.html")
            .filter("HTML", &["html", "htm"])
            .syntax(Language::Html)
            .stats(true);
        let ev = w::io_split(ui, spec, &mut self.input, &self.output, None);
        if ev.input_changed {
            self.dirty = true;
        }
        if ev.swap {
            std::mem::swap(&mut self.input, &mut self.output);
            self.mode = self.mode.flip();
            self.dirty = true;
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.mode = Mode::Decode;
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
