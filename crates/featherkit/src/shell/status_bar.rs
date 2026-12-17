//! Status bar along the bottom of the window frame (Winc's status bar).
//!
//! Left: where you are (`FeatherKit › Category › Tool`). Right: the current output's size, an
//! update notice, and quick toggles for window pinning, appearance and settings.

use cpui::{Appearance, IconName, Ui, t};

use crate::actions::Command;
use crate::app::Page;
use crate::i18n;
use crate::registry::meta;
use crate::settings::AppearancePref;
use crate::theme;
use crate::widgets::format_byte_size;

/// Height of the status bar.
pub const STATUS_H: f32 = 28.0;

/// Interactions reported by the status bar.
#[derive(Debug, Default, Clone, Copy)]
pub struct StatusEvents {
    pub toggle_pin: bool,
    pub open_update: bool,
    /// The appearance was cycled to this preference.
    pub appearance: Option<AppearancePref>,
}

/// What the status bar shows.
pub struct StatusInfo<'a> {
    pub page: Page,
    /// Output of the current tool, for the size readout.
    pub output: Option<&'a str>,
    /// Version tag of an available update.
    pub update: Option<&'a str>,
    pub pinned: bool,
    pub appearance: AppearancePref,
}

/// Draws the status bar.
pub fn show(ui: &mut Ui<'_>, info: &StatusInfo<'_>) -> StatusEvents {
    let mut ev = StatusEvents::default();
    let t = ui.theme();
    let dim = theme::text_dim(&t);

    ui.row()
        .w_fill()
        .h(STATUS_H)
        .pl(theme::ISLAND_GAP + 8.0)
        .pr(theme::ISLAND_GAP + 2.0)
        .gap(6)
        .items_center()
        .text_sm()
        .children(|ui| {
            // Breadcrumbs
            ui.row()
                .w_fill()
                .gap(6)
                .items_center()
                .children(|ui| match info.page {
                    Page::Home => {
                        ui.text(t!("app-title")).muted().truncate();
                        crumb_arrow(ui, dim);
                        ui.text(t!("app-home")).truncate();
                    }
                    Page::Tool(key) => {
                        let m = meta(key.tool);
                        ui.text(t!("app-title")).muted().truncate();
                        crumb_arrow(ui, dim);
                        ui.text(i18n::msg(m.category.label_id())).muted().truncate();
                        crumb_arrow(ui, dim);
                        ui.text(i18n::msg(m.name_id)).truncate();
                    }
                });

            if let Some(out) = info.output.filter(|s| !s.is_empty()) {
                let size = format_byte_size(out.len());
                let lines = out.lines().count();
                ui.text(format_args!(
                    "{} · {}",
                    t!("common-bytes", size = size),
                    t!("common-lines", count = lines)
                ))
                .muted();
            }

            if let Some(version) = info.update
                && ui
                    .button(t!("status-update", version = version))
                    .link()
                    .small()
                    .icon(IconName::Download)
                    .clicked()
            {
                ev.open_update = true;
            }

            let mut pinned = info.pinned;
            let pin_label = if info.pinned {
                t!("app-pin-on")
            } else {
                t!("app-pin-off")
            };
            if ui
                .toggle(&mut pinned, &pin_label)
                .small()
                .icon(IconName::Pin)
                .icon_only()
                .tooltip(&pin_label)
                .changed()
            {
                ev.toggle_pin = true;
            }

            let (icon, next) = match info.appearance {
                AppearancePref::System => (IconName::Monitor, AppearancePref::Light),
                AppearancePref::Light => (IconName::Sun, AppearancePref::Dark),
                AppearancePref::Dark => (IconName::Moon, AppearancePref::System),
            };
            let label = t!(
                "status-appearance",
                mode = appearance_label(info.appearance).to_string()
            );
            if ui
                .button(&label)
                .ghost()
                .small()
                .icon(icon)
                .icon_only()
                .tooltip(&label)
                .clicked()
            {
                ui.set_appearance(Appearance::from(next));
                ev.appearance = Some(next);
            }

            ui.button(t!("app-settings"))
                .ghost()
                .small()
                .icon(IconName::Settings)
                .icon_only()
                .tooltip(t!("app-settings"))
                .action(Command::OpenSettings);
        });

    ev
}

fn crumb_arrow(ui: &mut Ui<'_>, color: cpui::Color) {
    ui.icon(IconName::ChevronRight).size(10).text_color(color);
}

/// Localized name of an appearance preference.
pub fn appearance_label(pref: AppearancePref) -> cpui::i18n::Message<'static> {
    match pref {
        AppearancePref::System => t!("settings-theme-system"),
        AppearancePref::Light => t!("settings-theme-light"),
        AppearancePref::Dark => t!("settings-theme-dark"),
    }
}
