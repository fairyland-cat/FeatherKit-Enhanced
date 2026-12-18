//! Input-styled trigger that opens the Quick Search palette (the app's single search entry).

use cpui::{CursorIcon, IconName, Ui, t};

use crate::registry::visible_tools;
use crate::theme::{self, RADIUS_ROW};

/// Renders a search-box-looking button of the given `height` that fills its parent's width.
///
/// Styled like Winc's settings search field: card color, a faint edge, a dim magnifier and
/// placeholder, and the shortcut on the right. Returns `true` when clicked; the caller opens
/// the Quick Search palette.
pub fn search_trigger(ui: &mut Ui<'_>, height: f32) -> bool {
    let t = ui.theme();
    let dim = theme::text_dim(&t);
    let (_, resp) = ui
        .row()
        .w_fill()
        .h(height)
        .pl(10)
        .pr(6)
        .gap(8)
        .items_center()
        .bg(t.surface)
        .border(1, t.border)
        .rounded(RADIUS_ROW)
        .hover(|s| s.border(1, t.border_strong))
        .active(|s| s.bg(t.muted))
        .children_with_response(|ui| {
            ui.icon(IconName::Search).size(14).text_color(dim);
            ui.text(t!("app-home-search", count = visible_tools().count()))
                .text_sm()
                .text_color(dim)
                .w_fill()
                .truncate();
            ui.text("Ctrl K").text_sm().text_color(dim);
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp.clicked()
}
