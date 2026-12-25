//! Reusable composite widgets built strictly from native CPUI primitives.

pub mod copy;
pub mod fit;
pub mod io_panel;
pub mod job;
pub mod modal;
pub mod option_row;
pub mod page;
pub mod search_trigger;
pub mod send_to;
pub mod slim_scroll;

pub use copy::{copy_button, copy_icon_button, value_row, value_row_with_badge};
pub use fit::{fit_rows, row_advance, set_viewport};
pub use io_panel::{
    IoEvents, IoSpec, WIDE_BREAKPOINT, input_panel, io_split, mono_view, output_panel,
    panel_header, set_syntax_highlight, status_line, syntax_highlight_enabled,
};
pub use job::{Job, ProgressJob};
pub use modal::{ModalPlace, ModalSpec, modal};
pub use option_row::option_row;
pub use page::{
    block_title, format_byte_size, group, group_caption, group_section, inline_field, section,
    toolbar,
};
pub use search_trigger::search_trigger;
pub use send_to::send_to_menu;
pub use slim_scroll::{SlimScrollSpec, slim_scroll};
