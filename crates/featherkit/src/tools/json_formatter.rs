//! JSON Formatter, validator, and native tree browser.

use cpui::{IconName, Ui, t};
use featherkit_core::format::json::{
    JsonIndent, JsonNodeKind, JsonOptions, JsonTreeNode, build_json_tree, filter_json_tree,
    format_json, parse_json,
};
use featherkit_core::highlight::Language;

use crate::registry::ToolId;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

const LARGE_INPUT_THRESHOLD: usize = 256 * 1024;
const MAX_TREE_NODES: usize = 5000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ViewMode {
    #[default]
    Text,
    Tree,
}

struct JsonJobResult {
    output: String,
    tree: Option<(JsonTreeNode, bool)>,
    error: Option<String>,
}

/// UI state for the JSON Formatter tool.
#[derive(Default)]
pub struct JsonFormatterTool {
    indent: JsonIndent,
    sort_keys: bool,
    view: ViewMode,
    input: String,
    output: String,
    tree: Option<(JsonTreeNode, bool)>,
    tree_filter: String,
    selected_node: Option<usize>,
    error: Option<String>,
    dirty: bool,
    job: w::Job<JsonJobResult>,
}

impl JsonFormatterTool {
    fn compute_sync(input: &str, opts: JsonOptions, want_tree: bool) -> JsonJobResult {
        if input.trim().is_empty() {
            return JsonJobResult {
                output: String::new(),
                tree: None,
                error: None,
            };
        }
        match format_json(input, opts) {
            Ok(formatted) => {
                let tree = if want_tree {
                    parse_json(&formatted)
                        .ok()
                        .map(|val| build_json_tree(&val, MAX_TREE_NODES))
                } else {
                    None
                };
                JsonJobResult {
                    output: formatted,
                    tree,
                    error: None,
                }
            }
            Err(err) => JsonJobResult {
                output: String::new(),
                tree: None,
                error: Some(err.to_string()),
            },
        }
    }

    fn trigger_recompute(&mut self, ui: &Ui<'_>) {
        let opts = JsonOptions {
            indent: self.indent,
            sort_keys: self.sort_keys,
        };
        let want_tree = self.view == ViewMode::Tree;
        if self.input.len() > LARGE_INPUT_THRESHOLD {
            let input = self.input.clone();
            self.job
                .spawn(ui, move || Self::compute_sync(&input, opts, want_tree));
        } else {
            self.job.cancel();
            let res = Self::compute_sync(&self.input, opts, want_tree);
            self.apply_result(res);
        }
    }

    fn apply_result(&mut self, res: JsonJobResult) {
        self.output = res.output;
        self.tree = res.tree;
        self.error = res.error;
        self.selected_node = None;
    }
}

fn render_tree_node(tree_ui: &mut cpui::TreeUi<'_, '_, usize>, node: &JsonTreeNode, depth: usize) {
    let icon = match node.kind {
        JsonNodeKind::Object => IconName::Braces,
        JsonNodeKind::Array => IconName::Brackets,
        JsonNodeKind::String => IconName::Quote,
        JsonNodeKind::Number => IconName::Hash,
        JsonNodeKind::Bool => IconName::SquareCheck,
        JsonNodeKind::Null => IconName::MinusCircle,
    };
    if node.children.is_empty() {
        tree_ui.item(node.id, &node.label).icon(icon).show();
    } else {
        tree_ui
            .item(node.id, &node.label)
            .icon(icon)
            .default_open(depth < 2)
            .children(|child_ui| {
                for child in &node.children {
                    render_tree_node(child_ui, child, depth + 1);
                }
            });
    }
}

fn find_node(node: &JsonTreeNode, target: usize) -> Option<&JsonTreeNode> {
    if node.id == target {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_node(child, target) {
            return Some(found);
        }
    }
    None
}

impl Tool for JsonFormatterTool {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        if let Some(res) = self.job.poll() {
            self.apply_result(res);
        }

        let has_valid = !self.output.is_empty() && self.error.is_none();
        w::toolbar(
            ui,
            self,
            |ui, this| {
                w::inline_field(ui, IconName::Indent, t!("common-indent"), |ui| {
                    let opts = [
                        (JsonIndent::TwoSpaces, t!("common-indent-2")),
                        (JsonIndent::FourSpaces, t!("common-indent-4")),
                        (JsonIndent::Tab, t!("common-indent-tab")),
                        (JsonIndent::Minify, t!("common-indent-minify")),
                    ];
                    if ui.select(&mut this.indent, &opts).w(130).changed() {
                        this.dirty = true;
                    }
                });
                if ui
                    .toggle(&mut this.sort_keys, t!("json-sort-keys"))
                    .icon(IconName::Sort)
                    .outline()
                    .tooltip(t!("json-sort-keys-desc"))
                    .changed()
                {
                    this.dirty = true;
                }
            },
            |ui, this| {
                if this.job.running() {
                    ui.spinner();
                }
                let tabs = [
                    (ViewMode::Text, t!("json-view-text")),
                    (ViewMode::Tree, t!("json-view-tree")),
                ];
                if ui.tabs(&mut this.view, &tabs).changed()
                    && this.view == ViewMode::Tree
                    && this.tree.is_none()
                    && !this.input.is_empty()
                {
                    this.dirty = true;
                }
                if let Some(target) = w::send_to_menu(
                    ui,
                    &[
                        ToolId::JsonPath,
                        ToolId::JsonYaml,
                        ToolId::JsonToml,
                        ToolId::CsvJson,
                        ToolId::JsonToCode,
                    ],
                    has_valid,
                ) {
                    *cx.navigate = Some((target, this.output.clone()));
                }
            },
        );

        let spec = w::IoSpec::new("json-formatter")
            .save_name("formatted.json")
            .filter("JSON", &["json"])
            .syntax(Language::Json)
            .allow_swap(false)
            .stats(true)
            .validity(true);

        match self.view {
            ViewMode::Text => {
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
            }
            ViewMode::Tree => {
                let wide = ui.available_width() >= w::WIDE_BREAKPOINT;
                let advance = w::row_advance(ui);
                let valid = (!self.input.trim().is_empty()).then_some(self.error.is_none());
                let mut input_changed = false;

                let draw_tree = |ui: &mut Ui<'_>,
                                 tree: &Option<(JsonTreeNode, bool)>,
                                 filter: &mut String,
                                 selected: &mut Option<usize>,
                                 error: Option<&str>,
                                 tree_h: f32| {
                    ui.column().w_fill().gap(6).children(|ui| {
                        let selected_ref = match (tree, *selected) {
                            (Some((root, _)), Some(sel)) => find_node(root, sel),
                            _ => None,
                        };
                        w::panel_header(
                            ui,
                            t!("json-view-tree"),
                            |ui| {
                                w::status_line(ui, valid, None);
                                if let Some(node) = selected_ref {
                                    ui.badge(&node.path);
                                }
                            },
                            |ui| {
                                if let Some(node) = selected_ref {
                                    if ui
                                        .button(t!("json-tree-copy-path"))
                                        .ghost()
                                        .small()
                                        .icon(IconName::Copy)
                                        .icon_only()
                                        .tooltip(t!("json-tree-copy-path"))
                                        .clicked()
                                    {
                                        ui.copy_text(&node.path);
                                        ui.toast(t!("common-copied")).success();
                                    }
                                    if ui
                                        .button(t!("json-tree-copy-value"))
                                        .ghost()
                                        .small()
                                        .icon(IconName::Braces)
                                        .icon_only()
                                        .tooltip(t!("json-tree-copy-value"))
                                        .clicked()
                                    {
                                        ui.copy_text(&node.value_json);
                                        ui.toast(t!("common-copied")).success();
                                    }
                                }
                            },
                        );
                        if let Some((root, truncated)) = tree {
                            ui.text_input(filter)
                                .icon(IconName::Search)
                                .placeholder(t!("json-tree-search"))
                                .clearable()
                                .small()
                                .w_fill();
                            if *truncated {
                                ui.alert(t!("json-tree-truncated", limit = MAX_TREE_NODES))
                                    .warning();
                            }
                            let filtered = filter_json_tree(root, filter);
                            let panel_bg = crate::theme::group_bg(&ui.theme());
                            let inner_h = (tree_h - 32.0).max(120.0);
                            if let Some(ref view_root) = filtered {
                                ui.scroll()
                                    .w_fill()
                                    .h(inner_h)
                                    .p(8)
                                    .bg(panel_bg)
                                    .rounded(crate::theme::RADIUS_PANEL)
                                    .children(|ui| {
                                        ui.tree(selected).children(|tree_ui| {
                                            render_tree_node(tree_ui, view_root, 0);
                                        });
                                    });
                            } else {
                                ui.column()
                                    .w_fill()
                                    .h(inner_h)
                                    .center()
                                    .bg(panel_bg)
                                    .rounded(crate::theme::RADIUS_PANEL)
                                    .children(|ui| {
                                        ui.empty(t!("json-tree-no-match")).icon(IconName::Search);
                                    });
                            }
                        } else if let Some(err) = error {
                            ui.alert(err).title(t!("common-error")).danger();
                        } else {
                            let panel_bg = crate::theme::group_bg(&ui.theme());
                            ui.column()
                                .w_fill()
                                .h(tree_h)
                                .center()
                                .bg(panel_bg)
                                .rounded(crate::theme::RADIUS_PANEL)
                                .children(|ui| {
                                    ui.empty(t!("json-tree-empty")).icon(IconName::Braces);
                                });
                        }
                    });
                };

                let panels = if wide { 1 } else { 2 };
                w::fit_rows(ui, "json-formatter-tree", panels, 6, |ui, rows| {
                    let tree_h = rows as f32 * advance + 14.0;
                    if wide {
                        ui.row().w_fill().gap(12).items_start().children(|ui| {
                            ui.column().w_fill().children(|ui| {
                                input_changed = w::input_panel(
                                    ui,
                                    &spec,
                                    t!("common-input"),
                                    &mut self.input,
                                    rows,
                                );
                            });
                            ui.column().w_fill().children(|ui| {
                                draw_tree(
                                    ui,
                                    &self.tree,
                                    &mut self.tree_filter,
                                    &mut self.selected_node,
                                    self.error.as_deref(),
                                    tree_h,
                                );
                            });
                        });
                    } else {
                        ui.column().w_fill().gap(8).children(|ui| {
                            input_changed = w::input_panel(
                                ui,
                                &spec,
                                t!("common-input"),
                                &mut self.input,
                                rows,
                            );
                            draw_tree(
                                ui,
                                &self.tree,
                                &mut self.tree_filter,
                                &mut self.selected_node,
                                self.error.as_deref(),
                                tree_h,
                            );
                        });
                    }
                });

                if input_changed {
                    self.dirty = true;
                }
            }
        }

        if self.dirty {
            self.trigger_recompute(ui);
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
