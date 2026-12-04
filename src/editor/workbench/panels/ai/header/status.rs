//! 计数、当前会话及模型状态仅派生真实宿主数据，不持有另一份会话状态。
use super::*;

pub(super) fn count_label(state: &EditorWorkbenchState) -> String {
    format!(
        "{} {}",
        t("editor.ai_history_label"),
        state.ai_model.conversations.len()
    )
}
pub(super) fn metadata(state: &EditorWorkbenchState) -> String {
    if state.ai_model.activity.model_requests > 0 {
        return usage::summary(&state.ai_model.activity);
    }
    if state.ai_model.busy {
        let activity = &state.ai_model.activity;
        if activity.provider_elapsed_ms.is_some() && activity::uses_provider_clock(activity.phase) {
            return format!(
                "{} · {}B / {}工具 · 已收{}B · 空闲超时{}s",
                activity.detail,
                activity.request_bytes,
                activity.request_tool_count,
                activity.response_bytes,
                activity.idle_timeout_ms / 1_000,
            );
        }
        return activity.detail.clone();
    }
    if state.ai_model.history_busy {
        return t("editor.ai_history_working");
    }
    match state
        .ai_model
        .conversations
        .iter()
        .find(|session| session.id == state.ai_model.conversation_id)
    {
        Some(session) => format!(
            "{} · {}",
            t("editor.ai_current_saved"),
            message_count(session.message_count)
        ),
        None => t("editor.ai_current_unsent"),
    }
}
pub(super) fn message_count(count: u32) -> String {
    t("editor.ai_message_count").replace("{count}", &count.to_string())
}
/// 进度使用原composer提示行，不越过36px标题行盖住首条回复。
pub(in crate::editor::workbench::panels::ai) fn hint_text(state: &EditorWorkbenchState) -> String {
    if state.ai_model.busy {
        activity::phase_label(state.ai_model.activity.phase)
    } else if state.ai_model.history_busy {
        t("editor.ai_history_working")
    } else {
        t("editor.ai_composer_hint")
    }
}
fn text(ctx: &mut UIRenderContext, bounds: Rect, label: &str, size: f32, color: [f32; 4]) {
    ctx.push_clip(bounds);
    let fitted = crate::core::text_fit::fit_text(ctx, label, (bounds.width - 8.0).max(0.0), size);
    draw_label(
        ctx,
        &fitted,
        bounds.x + 4.0,
        bounds.y + bounds.height / 2.0,
        size,
        color,
    );
    ctx.pop_clip();
}

pub(in crate::editor::workbench::panels::ai) fn render_footer(
    ctx: &mut UIRenderContext,
    panel: Rect,
    state: &EditorWorkbenchState,
) {
    if !geometry::compact(panel) && geometry::model_rect(panel).width > 0. {
        text(
            ctx,
            geometry::model_rect(panel),
            &state.ai_model.model_label,
            11.5,
            editor_colors(&ctx.theme).muted_text,
        );
    }
}
