//! 图标与省略路径沿原Tooltip显示，不把目录详情永久塞入紧凑行。
use super::*;
use crate::editor::workbench::state::tool_panel::EditorToolPanelSession;
use crate::{Component, Tooltip, TooltipPlacement, UIRenderContext};

pub(super) fn render(
    ctx: &mut UIRenderContext,
    session: &EditorToolPanelSession,
    layout: &ToolPanelLayout,
) {
    let target = session.hover_point.and_then(|point| layout.hits.iter().rev().find_map(|(hit, bounds)| {
        if !bounds.contains(point) {
            return None;
        }
        if !layout.content_clip.contains(point)
            && !matches!(hit, ToolPanelHit::Action(id) if matches!(id.as_str(), "commit" | "init" | "refresh"))
        {
            return None;
        }
        let action = match hit {
            ToolPanelHit::TableAction(_, _, action) | ToolPanelHit::Action(action) => action,
            ToolPanelHit::TableRow(_, row) => return Some((*bounds, row.to_string())),
            _ => return None,
        };
        session
            .model
            .actions
            .iter()
            .find(|item| item.id == *action && item.visible)
            .map(|item| (*bounds, item.label.clone()))
    })).or_else(|| session.scm_actions.tooltip_target(layout));
    let Some((bounds, label)) = target else {
        return;
    };
    let mut tooltip = Tooltip::new("", label)
        .show_trigger(false)
        .placement(TooltipPlacement::Bottom)
        .position(bounds.x, bounds.y)
        .size(bounds.width, bounds.height);
    tooltip.set_open(true);
    let [m11, m12, m13, m21, m22, m23] = ctx.get_transform_matrix();
    let parent = crate::Transform2D {
        m11,
        m12,
        m13,
        m21,
        m22,
        m23,
    };
    tooltip.update_transform(&parent);
    Component::render(&mut tooltip, ctx);
}
