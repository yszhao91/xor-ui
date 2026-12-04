//! 层级面板。

use xor_ui::core::component::Component;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Rect, UIRenderContext, current_theme, t};
use xor_ui::data_display::TreeConfig;
use xor_ui::{StyleProps, Tree};

#[cfg(test)]
use xor_ui::TreeNode;

use super::super::model::EditorEntity;
use super::super::state::EditorWorkbenchState;
use super::{draw_label, draw_panel_block, draw_panel_outline, editor_colors, inset_rect};

#[path = "hierarchy/cache.rs"]
mod cache;
#[path = "hierarchy/projection.rs"]
mod projection;
#[path = "hierarchy/search.rs"]
mod search;
pub(in crate::editor::workbench) use search::configure_hierarchy_search;

#[cfg(test)]
#[path = "hierarchy/tests.rs"]
mod tests;

#[cfg(test)]
pub(in crate::editor::workbench) fn hierarchy_entity_rows(
    rect: Rect,
    entities: &[EditorEntity],
) -> Vec<(EditorEntity, Rect)> {
    super::super::layout::hierarchy_entity_rows(rect, entities)
}

pub(in crate::editor::workbench) fn hierarchy_tree_rect(rect: Rect) -> Rect {
    super::super::layout::hierarchy_tree_rect(rect)
}

#[cfg(test)]
pub(in crate::editor::workbench) fn hierarchy_tree_nodes(
    entities: &[EditorEntity],
) -> Vec<TreeNode> {
    projection::build_nodes(entities)
}

fn tree_config() -> TreeConfig {
    let colors = editor_colors(&current_theme());
    let mut config = TreeConfig::new()
        .selectable(true)
        .multiple(true)
        .show_line(true)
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
        .text_style(StyleProps::new().color(colors.text).font_size(13.0))
        .line_style(StyleProps::new().color(colors.border));
    config.row_height = 26.0;
    config.indent = 14.0;
    config
}

pub(in crate::editor::workbench) fn hierarchy_tree_for_state(
    rect: Rect,
    state: &EditorWorkbenchState,
) -> Tree {
    let tree_rect = hierarchy_tree_rect(rect);
    let snapshot = cache::snapshot_for_state(state);
    let mut tree = Tree::virtualized(
        tree_config(),
        snapshot.model,
        snapshot.view,
        snapshot.expanded,
    )
    .shared_selected_keys(snapshot.selected, snapshot.selected_order)
    .primary_selected_key(state.selected_entity_id.clone())
    .hovered_key(
        state
            .hovered_entity_id
            .as_ref()
            .and_then(|hover| hover.for_panel("hierarchy"))
            .cloned(),
    )
    .scroll_row(state.hierarchy_scroll_row)
    .size(tree_rect.width, tree_rect.height)
    .position(tree_rect.x, tree_rect.y);
    tree.update_transform(&Transform2D::identity());
    tree
}

pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, state: &mut EditorWorkbenchState) {
    configure_hierarchy_search(&mut state.hierarchy_search, rect);
    // 首次绘制也同步父层真实位置，焦点/IME/命中不依赖之后一次输入事件补齐世界缓存。
    let (parent_x, parent_y) = ctx.get_current_transform();
    state
        .hierarchy_search
        .update_transform(&Transform2D::translate(parent_x, parent_y));
    Component::render(&mut state.hierarchy_search, ctx);

    let mut tree = hierarchy_tree_for_state(rect, state);
    state.hierarchy_scroll_row = tree.current_scroll_row();
    tree.render(ctx);
    if tree.visible_row_count() == 0 && !state.hierarchy_search.value().trim().is_empty() {
        let bounds = hierarchy_tree_rect(rect);
        let label = xor_ui::core::text_fit::fit_text(
            ctx,
            &t("editor.hierarchy_no_matches"),
            bounds.width - 16.0,
            11.0,
        );
        draw_label(
            ctx,
            &label,
            bounds.x + 8.0,
            bounds.y + 15.0,
            11.0,
            editor_colors(&ctx.theme).subtle_text,
        );
    }
    render_drag_feedback(ctx, rect, state, &tree);
}

fn render_drag_feedback(
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &EditorWorkbenchState,
    tree: &Tree,
) {
    let Some(drag) = state.hierarchy_drag.as_ref().filter(|drag| drag.active) else {
        return;
    };
    let colors = editor_colors(&ctx.theme);
    let color = if drag.allowed {
        colors.accent
    } else {
        colors.warning
    };
    let target = drag
        .target_parent_id
        .as_deref()
        .and_then(|key| tree.row_rect_for_key(key))
        .unwrap_or_else(|| hierarchy_tree_rect(rect));
    draw_panel_outline(ctx, target, 4.0, 1.5, color);
    draw_panel_block(
        ctx,
        Rect::new(target.x, target.y, target.width, 2.0),
        1.0,
        color,
    );
    let badge = Rect::new(
        (drag.current.x + 12.0).min(rect.x + rect.width - 116.0),
        (drag.current.y + 12.0).min(rect.y + rect.height - 28.0),
        112.0,
        24.0,
    );
    draw_panel_block(ctx, badge, 5.0, colors.surface);
    draw_panel_outline(ctx, badge, 5.0, 1.0, color);
    draw_label(
        ctx,
        &format!("{} ×{}", t("editor.tool_move"), drag.entity_ids.len()),
        badge.x + 8.0,
        badge.y + 12.0,
        11.0,
        color,
    );
}
