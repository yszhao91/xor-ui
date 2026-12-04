//! 顶部生产控制只读投影原会话与设置动作，命中范围由唯一geometry提供。
use super::*;
mod actions;
mod controls;
#[cfg(test)]
mod responsive_tests;
mod status;
#[cfg(test)]
mod tests;
mod tooltip;
pub(in crate::editor::workbench) use controls::{configure, visit_controls};
pub(super) use status::{hint_text, render_footer};
pub(super) use tooltip::render_tooltip;
pub(super) fn render(ctx: &mut UIRenderContext, panel: Rect, state: &mut EditorWorkbenchState) {
    let (dx, dy) = ctx.get_current_transform();
    configure(
        state,
        panel,
        Transform2D {
            m13: dx,
            m23: dy,
            ..Transform2D::identity()
        },
    );
    Component::render(&mut state.ai_transcript.workbench.session_select, ctx);
    Component::render(&mut state.ai_transcript.workbench.actions.header, ctx);
}
