//! Native Markdown Preview rendered entirely with CPUI widgets.

use cpui::{IconName, TableColumn, Ui, t};
use featherkit_core::highlight::Language;
use featherkit_core::text::markdown::{MdBlock, MdRun, parse_markdown};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Markdown Preview tool.
pub struct MarkdownTool {
    input: String,
    blocks: Vec<MdBlock>,
    dirty: bool,
}

impl Default for MarkdownTool {
    fn default() -> Self {
        let sample = "# FeatherKit Markdown\n\nWrite **bold**, *italic*, `inline code`, and [links](https://cpui.io).\n\n- Lightweight CPU rendering\n- 100% native CPUI widgets\n\n> Simple, fast, offline.\n\n```rust\nfn main() {\n    println!(\"Hello, FeatherKit!\");\n}\n```\n";
        let blocks = parse_markdown(sample);
        Self {
            input: sample.to_owned(),
            blocks,
            dirty: false,
        }
    }
}

fn render_runs(ui: &mut Ui<'_>, runs: &[MdRun]) {
    let clicked = ui
        .rich_text::<String>(|rt| {
            for run in runs {
                if let Some(ref url) = run.link {
                    rt.link(&run.text, url.clone());
                } else if run.code {
                    rt.code(&run.text);
                } else if run.bold && run.italic {
                    rt.bold(&run.text).italic();
                } else if run.bold {
                    rt.bold(&run.text);
                } else if run.italic {
                    rt.italic(&run.text);
                } else {
                    rt.text(&run.text);
                }
            }
        })
        .selectable()
        .clicked_key();
    if let Some(url) = clicked {
        let _ = open::that(url);
    }
}

fn runs_plain_text(runs: &[MdRun]) -> String {
    let mut s = String::new();
    for r in runs {
        s.push_str(&r.text);
    }
    s
}

fn render_blocks(ui: &mut Ui<'_>, blocks: &[MdBlock]) {
    let t = ui.theme();
    for (idx, block) in blocks.iter().enumerate() {
        ui.key(("md-blk", idx), |ui| match block {
            MdBlock::Heading { level, runs } => {
                let text = runs_plain_text(runs);
                match level {
                    1 => {
                        ui.title(&text);
                    }
                    2 => {
                        ui.heading(&text);
                    }
                    _ => {
                        ui.text(&text).font_semibold();
                    }
                }
            }
            MdBlock::Paragraph(runs) => {
                render_runs(ui, runs);
            }
            MdBlock::CodeBlock { lang, code } => {
                ui.column()
                    .w_fill()
                    .p(12)
                    .gap(6)
                    .bg_muted()
                    .bordered()
                    .rounded_md()
                    .children(|ui| {
                        if !lang.is_empty() {
                            ui.row().w_fill().items_center().children(|ui| {
                                ui.badge(lang).primary();
                                ui.spacer();
                                w::copy_icon_button(ui, code);
                            });
                        }
                        ui.text(code).mono().text_sm().selectable();
                    });
            }
            MdBlock::BlockQuote(inner) => {
                let quote_bg = t.accent.mix(t.background, 0.94);
                ui.row()
                    .w_fill()
                    .bg(quote_bg)
                    .border(1, t.border)
                    .rounded_md()
                    .p(10)
                    .gap(10)
                    .items_stretch()
                    .children(|ui| {
                        ui.column()
                            .w(3)
                            .bg(t.accent)
                            .rounded_full()
                            .children(|_| {});
                        ui.column().w_fill().gap(6).children(|ui| {
                            render_blocks(ui, inner);
                        });
                    });
            }
            MdBlock::List {
                ordered,
                start,
                items,
            } => {
                ui.column().w_fill().gap(4).pl(8).children(|ui| {
                    for (i, item_runs) in items.iter().enumerate() {
                        ui.row().w_fill().gap(8).items_start().children(|ui| {
                            if *ordered {
                                ui.text(format_args!("{}.", *start + i as u64)).muted();
                            } else {
                                ui.text("•").muted();
                            }
                            ui.column().w_fill().children(|ui| {
                                render_runs(ui, item_runs);
                            });
                        });
                    }
                });
            }
            MdBlock::Table { headers, rows } => {
                if !headers.is_empty() {
                    let cols: Vec<TableColumn<'_>> =
                        headers.iter().map(|h| TableColumn::new(h)).collect();
                    let h = (rows.len() as f32 * 30.0 + 36.0).clamp(90.0, 260.0);
                    ui.table(&cols, rows.len()).h(h).show(|row, r_idx| {
                        for c_idx in 0..headers.len() {
                            let val = rows[r_idx].get(c_idx).map(String::as_str).unwrap_or("");
                            row.text(val);
                        }
                    });
                }
            }
            MdBlock::Rule => {
                ui.separator();
            }
            MdBlock::Image { alt, url } => {
                ui.row()
                    .p(8)
                    .gap(8)
                    .items_center()
                    .bg_muted()
                    .rounded_md()
                    .children(|ui| {
                        ui.icon(IconName::Image).text_color(t.muted_foreground);
                        let label = if alt.is_empty() { url } else { alt };
                        ui.text(label).text_sm().muted();
                    });
            }
        });
    }
}

impl Tool for MarkdownTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        let wide = ui.available_width() >= w::WIDE_BREAKPOINT;
        let advance = w::row_advance(ui);

        let spec = w::IoSpec::new("markdown")
            .save_name("document.md")
            .filter("Markdown", &["md", "markdown", "txt"])
            .syntax_in(Language::Markdown)
            .allow_swap(false);

        let mut changed = false;
        let draw_preview = |ui: &mut Ui<'_>, blocks: &[MdBlock], preview_h: f32| {
            ui.column().w_fill().gap(6).children(|ui| {
                w::panel_header(ui, t!("md-preview"), |_| {}, |_| {});
                let panel_bg = crate::theme::group_bg(&ui.theme());
                ui.scroll()
                    .w_fill()
                    .h(preview_h)
                    .p(16)
                    .gap(12)
                    .bg(panel_bg)
                    .rounded(crate::theme::RADIUS_PANEL)
                    .children(|ui| {
                        if blocks.is_empty() {
                            ui.column().w_fill().py(40).center().children(|ui| {
                                ui.empty(t!("md-empty")).icon(IconName::Markdown);
                            });
                        } else {
                            render_blocks(ui, blocks);
                        }
                    });
            });
        };

        let panels = if wide { 1 } else { 2 };
        w::fit_rows(ui, "markdown", panels, 8, |ui, rows| {
            let preview_h = rows as f32 * advance + 14.0;
            if wide {
                ui.row().w_fill().gap(12).items_start().children(|ui| {
                    ui.column().w_fill().children(|ui| {
                        changed = w::input_panel(ui, &spec, t!("md-editor"), &mut self.input, rows);
                    });
                    ui.column().w_fill().children(|ui| {
                        draw_preview(ui, &self.blocks, preview_h);
                    });
                });
            } else {
                ui.column().w_fill().gap(8).children(|ui| {
                    changed = w::input_panel(ui, &spec, t!("md-editor"), &mut self.input, rows);
                    draw_preview(ui, &self.blocks, preview_h);
                });
            }
        });

        if changed {
            self.dirty = true;
        }
        if self.dirty {
            self.blocks = parse_markdown(&self.input);
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.input.is_empty()).then_some(self.input.as_str())
    }
}
