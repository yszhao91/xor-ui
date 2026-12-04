//! Inspector 面板。

use xor_ui::core::component::Component;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Rect, UIRenderContext, t};
use xor_ui::{EditorInspector, PropertyGridValue};

use super::super::state::EditorWorkbenchState;
use super::{draw_panel_block, editor_colors, inset_rect, selected_entity};

mod presentation;
#[cfg(test)]
use presentation::selection_title;
use presentation::{draw_component_action, draw_header};

pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, state: &mut EditorWorkbenchState) {
    if !state.has_inspector_content() {
        render_empty(ctx, rect);
        return;
    }
    let title = state
        .tool_inspector
        .as_ref()
        .and_then(|tool| tool.session().document().scope.tool_title())
        .map(str::to_owned)
        .unwrap_or_else(|| selected_entity(state).label);
    let show_component_action = state.inspector_component_action_enabled();
    let layout = InspectorLayout::new(rect, show_component_action);

    ctx.push_clip(rect);
    draw_header(
        ctx,
        layout.header,
        state,
        &title,
        state.selected_inspector().component_count(),
    );

    let grid = state.selected_inspector_mut();
    configure_property_grid(grid, layout.properties);
    Component::render(grid, ctx);

    if show_component_action {
        draw_component_action(ctx, layout.action);
    }
    ctx.pop_clip();
}

/// 空选区必须呈现明确空态，不能继续显示导航锚点对应的旧 Inspector。
fn render_empty(ctx: &mut UIRenderContext, rect: Rect) {
    super::empty::render(
        ctx,
        inset_rect(rect, 6.0),
        xor_ui::SemanticIcon::Pointer,
        &t("workbench.selection.empty"),
        &t("workbench.selection.hint"),
    );
}

pub(crate) fn configure_property_grid(inspector: &mut EditorInspector, rect: Rect) {
    inspector.transform_mut().set_position(rect.x, rect.y);
    inspector.set_size(rect.width.max(1.0), rect.height.max(1.0));
    inspector.update_transform(&Transform2D::identity());
}

#[cfg(test)]
pub(crate) fn property_grid_rect(rect: Rect) -> Rect {
    property_grid_rect_with_component_action(rect, true)
}

pub(crate) fn property_grid_rect_with_component_action(rect: Rect, enabled: bool) -> Rect {
    InspectorLayout::new(rect, enabled).properties
}

pub(crate) fn add_component_rect(rect: Rect) -> Rect {
    InspectorLayout::new(rect, true).action
}

#[derive(Debug, Clone, Copy)]
struct InspectorLayout {
    header: Rect,
    properties: Rect,
    action: Rect,
}

impl InspectorLayout {
    fn new(rect: Rect, show_action: bool) -> Self {
        const GAP: f32 = 10.0;
        const HEADER_HEIGHT: f32 = 60.0;
        const ACTION_HEIGHT: f32 = 38.0;

        let inner = inset_rect(rect, 6.0);
        let header = Rect::new(
            inner.x,
            inner.y,
            inner.width,
            HEADER_HEIGHT.min(inner.height),
        );
        let action_height = if show_action { ACTION_HEIGHT } else { 0.0 };
        let action_y = (inner.bottom() - action_height).max(header.bottom() + GAP);
        let action = Rect::new(
            inner.x,
            action_y,
            inner.width,
            action_height.min((inner.bottom() - action_y).max(0.0)),
        );
        let properties_y = header.bottom() + GAP;
        let properties = Rect::new(
            inner.x,
            properties_y,
            inner.width,
            ((if show_action {
                action.y - GAP
            } else {
                inner.bottom()
            }) - properties_y)
                .max(0.0),
        );

        Self {
            header,
            properties,
            action,
        }
    }
}

#[cfg(test)]
#[path = "inspector_tests.rs"]
mod tests;
