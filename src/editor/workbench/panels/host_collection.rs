//! 宿主集合面板的通用呈现。

use xor_ui::core::component::Component;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Rect, UIRenderContext};
use xor_ui::data_display::TreeConfig;
use xor_ui::{StyleProps, Tree, TreeNode};

use super::super::state::EditorWorkbenchState;
use super::{draw_label, draw_panel_block, editor_colors, inset_rect};

const HEADER_HEIGHT: f32 = 30.0;

pub(in crate::editor::workbench) fn tree_rect(rect: Rect) -> Rect {
    let inner = inset_rect(rect, 4.0);
    Rect::new(
        inner.x,
        inner.y + HEADER_HEIGHT,
        inner.width,
        (inner.height - HEADER_HEIGHT).max(0.0),
    )
}

pub(in crate::editor::workbench) fn tree_for_state(
    panel_id: &str,
    rect: Rect,
    state: &EditorWorkbenchState,
) -> Tree {
    let colors = editor_colors(&xor_ui::core::current_theme());
    let nodes = state
        .host_panel_models
        .get(panel_id)
        .map(|model| {
            model
                .items
                .iter()
                .map(|item| TreeNode::new(item.entity_id.clone(), item.label.clone()))
                .collect()
        })
        .unwrap_or_default();
    let mut config = TreeConfig::new()
        .selectable(true)
        .multiple(true)
        .show_line(false)
        .style(StyleProps::new().background([0.0, 0.0, 0.0, 0.0]))
        .row_style(StyleProps::new().border_radius(5.0))
        .hover_style(
            StyleProps::new()
                .background(colors.hover_surface)
                .border_radius(5.0),
        )
        .selected_style(
            StyleProps::new()
                .background(colors.active_surface)
                .border_radius(5.0),
        )
        .text_style(StyleProps::new().color(colors.text).font_size(12.0));
    config.row_height = 26.0;
    config.indent = 0.0;
    let tree_rect = tree_rect(rect);
    let mut tree = Tree::new(config, nodes)
        .scroll_row(
            state
                .host_panel_scroll_rows
                .get(panel_id)
                .copied()
                .unwrap_or(0),
        )
        .selected_keys(state.selected_entity_ids.clone())
        .primary_selected_key(state.selected_entity_id.clone())
        .hovered_key(
            state
                .hovered_entity_id
                .as_ref()
                .and_then(|hover| hover.for_panel(panel_id))
                .cloned(),
        )
        .size(tree_rect.width, tree_rect.height)
        .position(tree_rect.x, tree_rect.y);
    tree.update_transform(&Transform2D::identity());
    tree
}

pub(super) fn render(
    panel_id: &str,
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &mut EditorWorkbenchState,
) {
    let colors = editor_colors(&ctx.theme);
    let inner = inset_rect(rect, 4.0);
    let summary = state
        .host_panel_models
        .get(panel_id)
        .map_or("", |model| model.summary.as_str());
    let header = Rect::new(inner.x, inner.y, inner.width, 26.0);
    draw_panel_block(ctx, header, 5.0, colors.muted_surface);
    draw_label(
        ctx,
        summary,
        header.x + 9.0,
        header.y + header.height / 2.0,
        11.0,
        colors.subtle_text,
    );
    let mut tree = tree_for_state(panel_id, rect, state);
    state
        .host_panel_scroll_rows
        .insert(panel_id.to_string(), tree.current_scroll_row());
    tree.render(ctx);
}
