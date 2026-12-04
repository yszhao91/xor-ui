//! 原唯一Tooltip路由读取Toolbar或Context来源；不保存第二提示/焦点状态。
use super::*;
pub(in crate::editor::workbench::panels::ai) fn render_tooltip(
    ctx: &mut UIRenderContext,
    panel: Rect,
    state: &EditorWorkbenchState,
) {
    let controls = &state.ai_transcript.workbench.actions;
    let context = state
        .ai_transcript
        .workbench
        .hovered_action
        .as_ref()
        .and_then(|hover| {
            let crate::editor::workbench::state::ai::AiHoverTarget::Context {
                key,
                bounds,
                source,
                ..
            } = &hover.value
            else {
                return None;
            };
            super::super::context::chips(panel, state)
                .into_iter()
                .find(|chip| chip.matches(key, *bounds, source))
                .map(|chip| (chip.bounds, chip.label))
        });
    let (rect, label) = if let Some(context) = context {
        context
    } else {
        let Some(action) = controls.tooltip_action() else {
            return;
        };
        let rect = match action {
            "new" | "retry_history" => geometry::new_session_rect(panel),
            "settings" => geometry::settings_rect(panel),
            "more" => geometry::more_rect(panel),
            "add_context" => geometry::add_context_rect(panel),
            "stop" => geometry::stop_rect(panel),
            "continue" => geometry::continue_rect(panel),
            _ => geometry::send_rect(panel),
        };
        let Some(label) = controls.all().iter().find_map(|toolbar| {
            toolbar
                .items
                .iter()
                .find(|item| item.key == action)
                .map(|item| item.tooltip_text().to_owned())
        }) else {
            return;
        };
        (rect, label)
    };
    let mut tooltip = crate::Tooltip::new("", label)
        .show_trigger(false)
        .placement(crate::TooltipPlacement::Top)
        .position(rect.x, rect.y)
        .size(rect.width, rect.height);
    // 原 Tooltip 必须同时取得真实按钮锚点及当前父世界变换，避让使用同一逻辑窗口。
    let (dx, dy) = ctx.get_current_transform();
    tooltip.update_transform(&Transform2D::translate(dx, dy));
    tooltip.set_open(true);
    Component::render(&mut tooltip, ctx);
}
