//! Cron Expression Parser with upcoming schedule table and field breakdown.

use cpui::{IconName, TableColumn, Ui, t};
use featherkit_core::convert::cron::{
    CronAnalysis, CronField, CronFieldInfo, DescribeLang, TokenMeaning, parse_cron,
};
use featherkit_core::highlight::{Language, tokenize};

use crate::i18n;
use crate::theme;

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

fn field_name(field: CronField) -> cpui::i18n::Message<'static> {
    i18n::msg(match field {
        CronField::Second => "cron-field-second",
        CronField::Minute => "cron-field-minute",
        CronField::Hour => "cron-field-hour",
        CronField::DayOfMonth => "cron-field-dom",
        CronField::Month => "cron-field-month",
        CronField::DayOfWeek => "cron-field-dow",
    })
}

fn field_meaning(f: &CronFieldInfo) -> String {
    let (value, range) = (f.value.as_str(), f.range);
    match &f.meaning {
        TokenMeaning::Any => t!("cron-token-any", range = range),
        TokenMeaning::Step(step) => t!("cron-token-step", step = step.as_str(), range = range),
        TokenMeaning::SteppedRange => t!("cron-token-stepped", value = value),
        TokenMeaning::List => t!("cron-token-list", value = value),
        TokenMeaning::Range => t!("cron-token-range", value = value),
        TokenMeaning::Exact => t!("cron-token-exact", value = value, range = range),
    }
    .to_string()
}

/// UI state for the Cron Parser tool.
pub struct CronTool {
    expr: String,
    with_seconds: bool,
    count: u32,
    analysis: Option<CronAnalysis>,
    error: Option<String>,
    /// UI language the current `analysis` description was produced in.
    chinese: bool,
    dirty: bool,
}

impl Default for CronTool {
    fn default() -> Self {
        let mut tool = Self {
            expr: "*/15 * * * *".to_owned(),
            with_seconds: false,
            count: 10,
            analysis: None,
            error: None,
            chinese: i18n::is_chinese(),
            dirty: false,
        };
        tool.recompute();
        tool
    }
}

impl CronTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.expr.trim().is_empty() {
            self.analysis = None;
            return;
        }
        let lang = if self.chinese {
            DescribeLang::Chinese
        } else {
            DescribeLang::English
        };
        match parse_cron(&self.expr, self.with_seconds, self.count as usize, lang) {
            Ok(a) => self.analysis = Some(a),
            Err(err) => {
                self.analysis = None;
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for CronTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        if self.chinese != i18n::is_chinese() {
            self.chinese = !self.chinese;
            self.dirty = true;
        }

        w::group(ui, |ui| {
            w::option_row(
                ui,
                IconName::CalendarCheck,
                t!("cron-expr"),
                None::<&str>,
                |ui| {
                    let (palette, tokens) = if w::syntax_highlight_enabled() {
                        let p = theme::syntax_palette(&ui.theme());
                        (Some(p), tokenize(&self.expr, Language::Cron))
                    } else {
                        (None, Vec::new())
                    };
                    let mut input = ui
                        .text_input(&mut self.expr)
                        .placeholder(t!("cron-expr-placeholder"))
                        .clearable()
                        .w(260);
                    if let Some(palette) = palette {
                        for tok in tokens.into_iter().take(200) {
                            input = input.highlight(tok.range, palette.background(tok.kind));
                        }
                    }
                    if input.changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(
                ui,
                IconName::Clock,
                t!("cron-with-seconds"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.with_seconds, "").changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(ui, IconName::Hash, t!("cron-count"), None::<&str>, |ui| {
                if ui.number_input(&mut self.count, 5..=50).w(110).changed() {
                    self.dirty = true;
                }
            });
        });

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        } else if let Some(ref analysis) = self.analysis {
            // Human summary
            w::section(ui, t!("cron-meaning"), |ui| {
                ui.alert(&analysis.description).primary();
            });

            // Upcoming occurrences table
            w::section(ui, t!("cron-next-runs"), |ui| {
                let c_idx = t!("cron-col-index").to_string();
                let c_time = t!("cron-col-time").to_string();
                let c_day = t!("cron-col-weekday").to_string();
                let c_rel = t!("cron-col-relative").to_string();
                let cols = [
                    TableColumn::new(&c_idx).w(52),
                    TableColumn::new(&c_time).w_fill(),
                    TableColumn::new(&c_day).w(96),
                    TableColumn::new(&c_rel).w(180),
                ];
                let h = (analysis.occurrences.len() as f32 * 30.0 + 36.0).clamp(120.0, 320.0);
                ui.table(&cols, analysis.occurrences.len())
                    .h(h)
                    .show(|row, i| {
                        let occ = &analysis.occurrences[i];
                        row.text(occ.index);
                        row.text(&occ.local_time).mono();
                        row.text(i18n::weekday(occ.weekday));
                        row.text(i18n::relative_time(occ.delta_secs)).muted();
                    });
            });

            // Field breakdown table
            w::section(ui, t!("cron-fields"), |ui| {
                let c_f = t!("cron-col-field").to_string();
                let c_e = t!("cron-col-expr").to_string();
                let c_d = t!("cron-col-desc").to_string();
                let cols = [
                    TableColumn::new(&c_f).w(140),
                    TableColumn::new(&c_e).w(120),
                    TableColumn::new(&c_d).w_fill(),
                ];
                let h = (analysis.fields.len() as f32 * 30.0 + 36.0).clamp(120.0, 240.0);
                ui.table(&cols, analysis.fields.len()).h(h).show(|row, i| {
                    let f = &analysis.fields[i];
                    row.text(field_name(f.field)).font_medium();
                    row.text(&f.value).mono();
                    row.text(field_meaning(f));
                });
            });
        }

        // Syntax cheatsheet card
        w::section(ui, t!("cron-cheatsheet"), |ui| {
            let panel_bg = crate::theme::group_bg(&ui.theme());
            ui.column()
                .w_fill()
                .p(12)
                .bg(panel_bg)
                .rounded(crate::theme::RADIUS_PANEL)
                .children(|ui| {
                    ui.text(t!("cron-cheatsheet-body")).mono().text_sm().muted();
                });
        });

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        let trimmed = text.trim();
        self.with_seconds = trimmed.split_whitespace().count() == 6;
        self.expr = trimmed.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        self.analysis.as_ref().map(|a| a.description.as_str())
    }
}
