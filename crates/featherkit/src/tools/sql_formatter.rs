//! SQL Formatter tool.

use cpui::{IconName, Ui, t};
use featherkit_core::format::sql::{SqlIndent, SqlOptions, format_sql};
use featherkit_core::highlight::Language;

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the SQL Formatter tool.
pub struct SqlFormatterTool {
    indent: SqlIndent,
    uppercase_keywords: bool,
    lines_between: u8,
    input: String,
    output: String,
    dirty: bool,
}

impl Default for SqlFormatterTool {
    fn default() -> Self {
        Self {
            indent: SqlIndent::TwoSpaces,
            uppercase_keywords: true,
            lines_between: 1,
            input: String::new(),
            output: String::new(),
            dirty: false,
        }
    }
}

impl SqlFormatterTool {
    fn recompute(&mut self) {
        let opts = SqlOptions {
            indent: self.indent,
            uppercase_keywords: self.uppercase_keywords,
            lines_between_queries: self.lines_between,
        };
        self.output = format_sql(&self.input, opts);
    }
}

impl Tool for SqlFormatterTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                w::inline_field(ui, IconName::Indent, t!("common-indent"), |ui| {
                    let indents = [
                        (SqlIndent::TwoSpaces, t!("common-indent-2")),
                        (SqlIndent::FourSpaces, t!("common-indent-4")),
                        (SqlIndent::Tab, t!("common-indent-tab")),
                    ];
                    if ui.select(&mut this.indent, &indents).w(130).changed() {
                        this.dirty = true;
                    }
                });
                w::inline_field(ui, IconName::AlignJustify, t!("sql-lines-between"), |ui| {
                    if ui
                        .number_input(&mut this.lines_between, 0..=4)
                        .w(110)
                        .changed()
                    {
                        this.dirty = true;
                    }
                });
                if ui
                    .toggle(&mut this.uppercase_keywords, t!("sql-uppercase"))
                    .icon(IconName::Type)
                    .outline()
                    .tooltip(t!("sql-uppercase-desc"))
                    .changed()
                {
                    this.dirty = true;
                }
            },
            |_, _| {},
        );

        let spec = w::IoSpec::new("sql-formatter")
            .save_name("formatted.sql")
            .filter("SQL", &["sql"])
            .syntax(Language::Sql)
            .allow_swap(false)
            .stats(true);
        let ev = w::io_split(ui, spec, &mut self.input, &self.output, None);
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
