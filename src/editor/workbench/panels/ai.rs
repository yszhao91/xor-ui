//! AI 会话视图的轻量装配；调用、批准与执行始终由宿主所有者处理。
use super::super::state::EditorWorkbenchState;
use super::{draw_label, draw_panel_block, draw_panel_outline, editor_colors, inset_rect};
use xor_ui::core::component::Component;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Rect, UIRenderContext, t};
use xor_ui::{InputType, InputVariant, StyleProps};
mod activity;
pub(in crate::editor::workbench) mod composer;
pub(in crate::editor::workbench) mod context;
#[cfg(test)]
#[path = "ai/detached_tests.rs"]
mod detached_tests;
mod eligibility;
pub(in crate::editor::workbench) mod empty;
mod execution;
pub(in crate::editor::workbench) use eligibility::can_submit;
pub(in crate::editor::workbench) mod geometry;
pub(in crate::editor::workbench) mod header;
#[cfg(test)]
#[path = "ai/interaction_tests.rs"]
mod interaction_tests;
#[cfg(test)]
#[path = "ai/tests.rs"]
mod tests;
pub(in crate::editor::workbench) mod transcript;
pub(in crate::editor::workbench) mod turns;
mod usage;
#[cfg(test)]
#[path = "ai/workbench_tests.rs"]
mod workbench_tests;
pub(in crate::editor::workbench) use geometry::input_rect;
#[cfg(test)]
pub(in crate::editor::workbench) use geometry::send_rect;
pub(in crate::editor::workbench) fn configure_input(state: &mut EditorWorkbenchState, rect: Rect) {
    let bounds = input_rect(rect);
    let colors = editor_colors(&xor_ui::current_theme());
    state.ai_input.size = (bounds.width, bounds.height);
    state
        .ai_input
        .transform_mut()
        .set_position(bounds.x, bounds.y);
    state.ai_input.config.input_type = InputType::Textarea;
    state.ai_input.config.disabled = state.ai_model.history_busy;
    state.ai_input.config.placeholder = t("workspace.ai_input");
    state.ai_input.config.variant = InputVariant::Borderless;
    state.ai_input.config.style = Some(
        StyleProps::new()
            .size(bounds.width, bounds.height)
            .background([0.0; 4])
            .border_width(0.0)
            .padding(2.0)
            .font_size(14.0)
            .placeholder_color(colors.subtle_text),
    );
}
pub(super) fn render(ctx: &mut UIRenderContext, rect: Rect, state: &mut EditorWorkbenchState) {
    composer::refresh(state);
    ctx.push_clip(rect);
    header::render(ctx, rect, state);
    transcript::render(ctx, rect, state);
    configure_input(state, rect);
    let composer = geometry::composer_rect(rect);
    draw_panel_block(ctx, composer, 8.0, ctx.theme.colors.bg_elevated);
    draw_panel_outline(
        ctx,
        composer,
        8.0,
        1.0,
        if state.ai_input.focused {
            ctx.theme.colors.primary
        } else {
            ctx.theme.colors.border
        },
    );
    let (dx, dy) = ctx.get_current_transform();
    state.ai_input.update_transform(&Transform2D {
        m13: dx,
        m23: dy,
        ..Transform2D::identity()
    });
    Component::render(&mut state.ai_input, ctx);
    let colors = editor_colors(&ctx.theme);
    context::render(ctx, rect, state);
    Component::render(&mut state.ai_transcript.workbench.agent_select, ctx);
    header::render_footer(ctx, rect, state);
    Component::render(&mut state.ai_transcript.workbench.actions.context, ctx);
    let hint = geometry::hint_rect(rect, !state.ai_model.busy && state.ai_model.can_continue);
    if hint.width > 0.0 {
        let label =
            crate::core::text_fit::fit_text(ctx, &header::hint_text(state), hint.width, 11.5);
        ctx.push_clip(hint);
        draw_label(
            ctx,
            &label,
            hint.x,
            hint.y + hint.height * 0.5,
            11.5,
            colors.subtle_text,
        );
        ctx.pop_clip();
    }
    Component::render(&mut state.ai_transcript.workbench.actions.submit, ctx);
    Component::render(&mut state.ai_transcript.workbench.actions.continuation, ctx);
    ctx.pop_clip();
    header::render_tooltip(ctx, rect, state);
}
pub(super) fn draw_action(ctx: &mut UIRenderContext, rect: Rect, label: &str, primary: bool) {
    let colors = editor_colors(&ctx.theme);
    draw_panel_block(
        ctx,
        rect,
        5.0,
        if primary {
            colors.accent
        } else {
            colors.muted_surface
        },
    );
    ctx.push_clip(rect);
    let label_width = ctx.measure_text(label, 12.0);
    draw_label(
        ctx,
        label,
        rect.x + ((rect.width - label_width) * 0.5).max(7.0),
        rect.y + rect.height * 0.5,
        12.0,
        if primary {
            [1.0, 1.0, 1.0, 1.0]
        } else {
            colors.muted_text
        },
    );
    ctx.pop_clip();
}
