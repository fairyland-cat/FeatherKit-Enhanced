//! First-run setup shown in the content card (Winc's "first-time setup" on its start page):
//! language, appearance, themes and window style apply as soon as they are clicked, and
//! "Get Started" switches to the start page.

use cpui::{Align, Ui, t};

use crate::registry::visible_tools;
use crate::settings::Settings;
use crate::shell::settings_page::{
    appearance_tabs, dark_theme_tiles, language_select, light_theme_tiles,
};
use crate::shell::window_chrome;
use crate::theme;
use crate::widgets as w;

/// Width of the setup column.
const COLUMN_W: f32 = 520.0;

/// Events emitted by the first-run setup.
#[derive(Debug, Clone, Copy, Default)]
pub struct WelcomeEvents {
    /// One or more preferences changed and should be saved.
    pub settings_changed: bool,
    /// User toggled the window chrome style (frameless <-> system).
    pub chrome_changed: bool,
}

/// Renders the first-run setup page.
pub fn show(ui: &mut Ui<'_>, settings: &mut Settings) -> WelcomeEvents {
    let mut ev = WelcomeEvents::default();
    let mut retheme = false;
    let t = ui.theme();
    let dim = theme::text_dim(&t);
    let (_, win_h) = ui.window_size();
    let top = (win_h * 0.07).clamp(20.0, 64.0);

    ui.scroll().fill().children(|ui| {
        ui.column()
            .w_fill()
            .items_center()
            .px(24)
            .pt(top)
            .pb(32)
            .children(|ui| {
                ui.column().w_fill().max_w(COLUMN_W).gap(20).children(|ui| {
                    ui.column().w_fill().px(4).gap(4).children(|ui| {
                        ui.text(t!("app-welcome-title"))
                            .text_size(t.font_size + 11.0);
                        ui.text(t!("app-welcome-desc", count = visible_tools().count()))
                            .text_color(dim);
                    });

                    preferences(ui, settings, &mut ev, &mut retheme);

                    ui.row()
                        .w_fill()
                        .px(4)
                        .gap(12)
                        .items_center()
                        .children(|ui| {
                            ui.text(t!("app-welcome-note"))
                                .text_sm()
                                .text_color(dim)
                                .w_fill();
                            if ui.button(t!("app-welcome-start")).primary().clicked() {
                                settings.welcome_shown = true;
                                ev.settings_changed = true;
                            }
                        });
                });
            });
    });

    if retheme {
        let (light, dark) = theme::build_themes(settings);
        ui.set_themes(light, dark);
    }

    ev
}

fn preferences(
    ui: &mut Ui<'_>,
    settings: &mut Settings,
    ev: &mut WelcomeEvents,
    retheme: &mut bool,
) {
    w::group_section(ui, t!("app-welcome-setup"), |ui| {
        setup_row(ui, t!("settings-language"), |ui| {
            ev.settings_changed |= language_select(ui, settings);
        });
        setup_row(ui, t!("settings-theme"), |ui| {
            ev.settings_changed |= appearance_tabs(ui, settings);
        });
        setup_row(ui, t!("settings-light-theme"), |ui| {
            if light_theme_tiles(ui, settings) {
                *retheme = true;
                ev.settings_changed = true;
            }
        });
        setup_row(ui, t!("settings-dark-theme"), |ui| {
            if dark_theme_tiles(ui, settings) {
                *retheme = true;
                ev.settings_changed = true;
            }
        });
        if window_chrome::supports_frameless() {
            setup_row(ui, t!("settings-window-frame"), |ui| {
                let modes = [
                    (false, t!("settings-window-frameless")),
                    (true, t!("settings-window-system")),
                ];
                if ui.tabs(&mut settings.use_system_titlebar, &modes).changed() {
                    ev.chrome_changed = true;
                    ev.settings_changed = true;
                }
            });
        }
    });
}

/// A setup row: name on the left, control on the right.
fn setup_row(ui: &mut Ui<'_>, name: impl std::fmt::Display, control: impl FnOnce(&mut Ui<'_>)) {
    w::page::enter_group_row(ui);
    ui.row()
        .w_fill()
        .min_h(48)
        .px(14)
        .py(8)
        .gap(16)
        .items_center()
        .children(|ui| {
            ui.text(name).w_fill().text_align(Align::Start);
            ui.row().gap(8).items_center().children(control);
        });
}
