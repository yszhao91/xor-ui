//! 一个请求只有一个助手容器，公开思考、续轮正文与工具进度在容器内组织。
use super::*;
use std::collections::HashSet;
#[path = "turn_tools.rs"]
mod tools;

fn cache_key(model: &crate::EditorAiModel, index: usize, thinking: bool) -> String {
    let key = turns::key(model, index);
    if thinking {
        format!("{key}:thinking")
    } else {
        key
    }
}
fn cache_height(
    ctx: &UIRenderContext,
    width: f32,
    state: &mut EditorWorkbenchState,
    index: usize,
    thinking: bool,
    keys: &mut HashSet<String>,
) -> f32 {
    let key = cache_key(&state.ai_model, index, thinking);
    keys.insert(key.clone());
    let text = turns::text(&state.ai_model, index, thinking);
    if text.is_empty() {
        return 0.0;
    }
    let revision = layout::text_revision(&text);
    let complete = !turns::messages(&state.ai_model, index)
        .iter()
        .any(|message| message.streaming);
    state
        .ai_transcript
        .cache
        .entry(key)
        .or_default()
        .update(ctx, &text, revision, (width - 24.0).max(1.0), complete)
        .height()
}
pub(super) fn prepare(
    ctx: &UIRenderContext,
    width: f32,
    state: &mut EditorWorkbenchState,
    index: usize,
    keys: &mut HashSet<String>,
) -> f32 {
    let key = turns::key(&state.ai_model, index);
    let has_thinking = !turns::text(&state.ai_model, index, true).is_empty();
    if has_thinking {
        keys.insert(format!("{key}:thinking"));
    }
    let thought = if has_thinking {
        28.0 + if state
            .ai_transcript
            .workbench
            .collapsed_reasoning
            .contains(&key)
        {
            0.0
        } else {
            cache_height(ctx, width, state, index, true, keys) + 8.0
        }
    } else {
        0.0
    };
    let body = cache_height(ctx, width, state, index, false, keys);
    36.0 + thought
        + body
        + if body > 0.0 { 10.0 } else { 0.0 }
        + tools::prepare(ctx, width, state, index, keys)
        + 40.0
}
fn markdown(
    ctx: &mut UIRenderContext,
    parent: Rect,
    content: Rect,
    state: &mut EditorWorkbenchState,
    key: &str,
    y: f32,
) -> f32 {
    let Some(layout) = state
        .ai_transcript
        .cache
        .get(key)
        .and_then(crate::MarkdownCache::layout)
    else {
        return 0.0;
    };
    let height = layout.height();
    let origin = crate::Point::new(parent.x + 12.0, y);
    let viewport = Rect::new(
        origin.x,
        origin.y.max(content.y),
        (parent.width - 24.0).max(0.0),
        (y + height).min(content.bottom()) - origin.y.max(content.y),
    );
    if viewport.height > 0.0 {
        let selection = state
            .ai_transcript
            .selection
            .as_ref()
            .filter(|selection| selection.cache_key == key)
            .map(|selection| selection.range);
        layout.render_selected(ctx, origin, viewport, selection);
        state.ai_transcript.markdown_hits.push(AiMarkdownHit {
            message_id: key.to_string(),
            cache_key: key.to_string(),
            origin,
            viewport,
        });
    }
    height
}
pub(super) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    content: Rect,
    state: &mut EditorWorkbenchState,
    index: usize,
) {
    let colors = editor_colors(&ctx.theme);
    let key = turns::key(&state.ai_model, index);
    draw_panel_block(ctx, rect, 8.0, colors.surface);
    ctx.push_clip(rect);
    draw_label(
        ctx,
        &t("editor.ai_role_assistant"),
        rect.x + 12.0,
        rect.y + 16.0,
        12.0,
        colors.accent,
    );
    let copy = Rect::new(rect.right() - 90.0, rect.y + 4.0, 78.0, 24.0);
    draw_action(ctx, copy, &t("editor.ai_copy_all"), false);
    state.ai_transcript.hits.push(AiPanelHit {
        rect: copy,
        action: AiPanelAction::Copy(key.clone()),
    });
    let mut y = rect.y + 36.0;
    if !turns::text(&state.ai_model, index, true).is_empty() {
        let collapsed = state
            .ai_transcript
            .workbench
            .collapsed_reasoning
            .contains(&key);
        let header = Rect::new(rect.x + 12.0, y, (rect.width - 24.0).max(0.0), 24.0);
        ctx.draw_semantic_icon(
            if collapsed {
                crate::SemanticIcon::ChevronRight
            } else {
                crate::SemanticIcon::ChevronDown
            },
            crate::Point::new(header.x, header.y + 4.0),
            14.0,
            colors.muted_text,
        );
        draw_label(
            ctx,
            &t("editor.ai_turn_reasoning"),
            header.x + 22.0,
            header.y + 12.0,
            12.0,
            colors.muted_text,
        );
        state.ai_transcript.hits.push(AiPanelHit {
            rect: header,
            action: AiPanelAction::ToggleReasoning(key.clone()),
        });
        y += 28.0;
        if !collapsed {
            y += markdown(ctx, rect, content, state, &format!("{key}:thinking"), y) + 8.0;
        }
    }
    let body = markdown(ctx, rect, content, state, &key, y);
    y += body + if body > 0.0 { 10.0 } else { 0.0 };
    tools::render(ctx, rect, content, state, index, y);
    // 长回复读到末尾也能复制全文，不要求重新滚到已离屏的标题。
    let copy = Rect::new(rect.right() - 90.0, rect.bottom() - 30.0, 78.0, 24.0);
    draw_action(ctx, copy, &t("editor.ai_copy_all"), false);
    state.ai_transcript.hits.push(AiPanelHit {
        rect: copy,
        action: AiPanelAction::Copy(key),
    });
    ctx.pop_clip();
}
