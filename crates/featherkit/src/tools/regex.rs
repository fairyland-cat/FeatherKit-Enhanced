//! Regular Expression Tester with live highlights, capture table, and replacement.

use cpui::{IconName, TableColumn, Ui, t};
use featherkit_core::highlight::{Language, tokenize};
use featherkit_core::testers::regex::{REGEX_PRESETS, RegexFlags, RegexResult, evaluate_regex};

use crate::i18n;
use crate::theme;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FlagKey {
    CaseInsensitive,
    MultiLine,
    DotAll,
    IgnoreWhitespace,
    SwapGreed,
}

/// UI state for the Regex Tester tool.
#[derive(Default)]
pub struct RegexTool {
    pattern: String,
    active_flags: Vec<FlagKey>,
    text: String,
    replacement: String,
    result: RegexResult,
    error: Option<String>,
    dirty: bool,
}

impl RegexTool {
    fn flags(&self) -> RegexFlags {
        RegexFlags {
            case_insensitive: self.active_flags.contains(&FlagKey::CaseInsensitive),
            multi_line: self.active_flags.contains(&FlagKey::MultiLine),
            dot_matches_new_line: self.active_flags.contains(&FlagKey::DotAll),
            ignore_whitespace: self.active_flags.contains(&FlagKey::IgnoreWhitespace),
            swap_greed: self.active_flags.contains(&FlagKey::SwapGreed),
        }
    }

    fn recompute(&mut self) {
        self.error = None;
        if self.pattern.is_empty() {
            self.result = RegexResult::default();
            return;
        }
        match evaluate_regex(&self.pattern, self.flags(), &self.text, &self.replacement) {
            Ok(res) => self.result = res,
            Err(err) => {
                self.result = RegexResult::default();
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for RegexTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("regex-pattern"), |ui| {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                let (palette, tokens) = if w::syntax_highlight_enabled() {
                    let p = theme::syntax_palette(&ui.theme());
                    (Some(p), tokenize(&self.pattern, Language::Regex))
                } else {
                    (None, Vec::new())
                };
                let mut input = ui
                    .text_input(&mut self.pattern)
                    .placeholder(t!("regex-pattern-placeholder"))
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
                if ui
                    .multi_toggle_group(&mut self.active_flags)
                    .outline()
                    .children(|g| {
                        g.item(FlagKey::CaseInsensitive, "i")
                            .tooltip(t!("regex-flag-i"));
                        g.item(FlagKey::MultiLine, "m").tooltip(t!("regex-flag-m"));
                        g.item(FlagKey::DotAll, "s").tooltip(t!("regex-flag-s"));
                        g.item(FlagKey::IgnoreWhitespace, "x")
                            .tooltip(t!("regex-flag-x"));
                        g.item(FlagKey::SwapGreed, "U").tooltip(t!("regex-flag-u"));
                    })
                {
                    self.dirty = true;
                }
                let preset_btn = ui
                    .button(t!("regex-presets"))
                    .outline()
                    .icon(IconName::TableOfContents)
                    .icon_end(IconName::ChevronDown)
                    .response();
                ui.dropdown_menu(&preset_btn).children(|ui| {
                    ui.menu_label(t!("regex-presets"));
                    for preset in REGEX_PRESETS {
                        ui.key(("regex-preset", preset.id), |ui| {
                            if ui
                                .menu_item(i18n::msg(preset.label_id))
                                .description(preset.pattern)
                                .clicked()
                            {
                                self.pattern = preset.pattern.to_owned();
                                if self.text.trim().is_empty() {
                                    self.text = preset.sample.to_owned();
                                }
                                self.dirty = true;
                            }
                        });
                    }
                });
            });
            ui.text(t!("regex-no-lookaround")).text_sm().muted();
        });

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        }

        let text_spec = w::IoSpec::new("regex-text")
            .allow_open(true)
            .allow_swap(false);
        if w::input_panel(ui, &text_spec, t!("regex-test-text"), &mut self.text, 7) {
            self.dirty = true;
        }

        if !self.pattern.is_empty() && self.error.is_none() {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if self.result.total_matches > 0 {
                    ui.badge(t!("regex-matches-count", count = self.result.total_matches))
                        .success()
                        .icon(IconName::Check);
                } else {
                    ui.badge(t!("regex-matches-count", count = 0usize));
                }
                if self.result.preview_truncated {
                    ui.text(t!("regex-preview-truncated")).text_sm().muted();
                }
            });

            // Highlighted preview via native rich_text
            if !self.result.preview_spans.is_empty() {
                w::section(ui, t!("regex-preview"), |ui| {
                    let panel_bg = crate::theme::group_bg(&ui.theme());
                    ui.scroll()
                        .w_fill()
                        .max_h(200)
                        .p(12)
                        .bg(panel_bg)
                        .rounded(crate::theme::RADIUS_PANEL)
                        .children(|ui| {
                            ui.rich_text::<()>(|rt| {
                                for span in &self.result.preview_spans {
                                    if span.matched {
                                        rt.code(&span.text).font_bold();
                                    } else {
                                        rt.text(&span.text);
                                    }
                                }
                            })
                            .selectable();
                        });
                });
            }

            // Matches table
            if !self.result.matches.is_empty() {
                let c_idx = t!("regex-col-index").to_string();
                let c_match = t!("regex-col-match").to_string();
                let c_span = t!("regex-col-range").to_string();
                let c_groups = t!("regex-col-groups").to_string();
                let cols = [
                    TableColumn::new(&c_idx).w(52),
                    TableColumn::new(&c_match).w(220),
                    TableColumn::new(&c_span).w(100),
                    TableColumn::new(&c_groups).w_fill(),
                ];
                let table_h = (self.result.matches.len() as f32 * 30.0 + 36.0).clamp(96.0, 260.0);
                ui.table(&cols, self.result.matches.len())
                    .h(table_h)
                    .show(|row, i| {
                        let m = &self.result.matches[i];
                        row.text(m.index);
                        row.text(&m.text).mono();
                        row.text(format_args!("{}..{}", m.byte_start, m.byte_end))
                            .mono();
                        row.text(m.groups.join(", ")).mono();
                    });
            }
        }

        // Replacement section
        w::section(ui, t!("regex-replace-section"), |ui| {
            if ui
                .text_input(&mut self.replacement)
                .placeholder(t!("regex-replace-placeholder"))
                .clearable()
                .w_fill()
                .changed()
            {
                self.dirty = true;
            }
            if !self.replacement.is_empty() && self.error.is_none() {
                let rep_spec = w::IoSpec::new("regex-replace").save_name("replaced.txt");
                w::output_panel(
                    ui,
                    &rep_spec,
                    t!("regex-replace-output"),
                    &self.result.replaced,
                    None,
                    6,
                );
            }
        });

        ui.collapsible(t!("regex-cheatsheet")).children(|ui| {
            let panel_bg = crate::theme::group_bg(&ui.theme());
            ui.column()
                .w_fill()
                .p(12)
                .gap(4)
                .bg(panel_bg)
                .rounded(crate::theme::RADIUS_PANEL)
                .children(|ui| {
                    ui.text(t!("regex-cheatsheet-classes"))
                        .mono()
                        .text_sm()
                        .selectable();
                    ui.text(t!("regex-cheatsheet-quantifiers"))
                        .mono()
                        .text_sm()
                        .selectable();
                    ui.text(t!("regex-cheatsheet-groups"))
                        .mono()
                        .text_sm()
                        .selectable();
                });
        });

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.text = text.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.result.replaced.is_empty()).then_some(self.result.replaced.as_str())
    }
}
