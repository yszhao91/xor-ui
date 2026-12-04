//! 集中工具过程：默认一行真实进度，展开才显示逐项记录及技术详情。
use super::*;
use std::collections::HashSet;

fn detail_height(
    ctx: &UIRenderContext,
    width: f32,
    state: &mut EditorWorkbenchState,
    tool_index: usize,
    keys: &mut HashSet<String>,
) -> f32 {
    let tool = &state.ai_model.tools[tool_index];
    if !state
        .ai_transcript
        .workbench
        .expanded_tools
        .contains(&tool.id)
    {
        return 0.0;
    }
    let mut height = 0.0;
    for (key, text, revision) in [
        (
            format!("a:{}", tool.id),
            tool.arguments.as_str(),
            layout::text_revision(&tool.arguments),
        ),
        execution::result(tool, &state.ai_model.messages).map_or(
            (String::new(), "", 0),
            |message| {
                (
                    format!("m:{}", message.id),
                    message.text.as_str(),
                    message.revision,
                )
            },
        ),
    ] {
        if text.is_empty() {
            continue;
        }
        keys.insert(key.clone());
        height += state
            .ai_transcript
            .cache
            .entry(key)
            .or_default()
            .update(ctx, text, revision, (width - 48.0).max(1.0), true)
            .height()
            + 24.0;
    }
    height
}
pub(super) fn prepare(
    ctx: &UIRenderContext,
    width: f32,
    state: &mut EditorWorkbenchState,
    index: usize,
    keys: &mut HashSet<String>,
) -> f32 {
    let tools = turns::tools(&state.ai_model, index);
    if tools.is_empty() {
        return 0.0;
    }
    let key = turns::key(&state.ai_model, index);
    let mut height = 30.0;
    if state.ai_transcript.workbench.expanded_tools.contains(&key) {
        for tool in tools {
            height += 28.0 + detail_height(ctx, width, state, tool, keys);
        }
    }
    height
}
pub(super) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    content: Rect,
    state: &mut EditorWorkbenchState,
    index: usize,
    mut y: f32,
) {
    let tools = turns::tools(&state.ai_model, index);
    if tools.is_empty() {
        return;
    }
    let colors = editor_colors(&ctx.theme);
    let key = turns::key(&state.ai_model, index);
    let expanded = state.ai_transcript.workbench.expanded_tools.contains(&key);
    let last = &state.ai_model.tools[*tools.last().unwrap()];
    let label = format!(
        "{} · {} {} · {} · {}",
        t("editor.ai_turn_activity"),
        tools.len(),
        t("editor.ai_turn_tools"),
        last.title,
        execution::status(last)
    );
    let header = Rect::new(rect.x + 12.0, y, (rect.width - 24.0).max(0.0), 26.0);
    draw_panel_block(ctx, header, 5.0, colors.muted_surface);
    ctx.draw_semantic_icon(
        if expanded {
            crate::SemanticIcon::ChevronDown
        } else {
            crate::SemanticIcon::ChevronRight
        },
        crate::Point::new(header.x + 6.0, header.y + 6.0),
        14.0,
        colors.muted_text,
    );
    ctx.push_clip(header);
    draw_label(
        ctx,
        &label,
        header.x + 26.0,
        y + 13.0,
        12.0,
        colors.muted_text,
    );
    ctx.pop_clip();
    state.ai_transcript.hits.push(AiPanelHit {
        rect: header,
        action: AiPanelAction::ExpandTool(key),
    });
    if !expanded {
        return;
    }
    y += 30.0;
    for index in tools {
        let tool = &state.ai_model.tools[index];
        let id = tool.id.clone();
        let title = execution::summary(tool);
        let argument_key = format!("a:{id}");
        let result_key = execution::result(tool, &state.ai_model.messages)
            .map(|message| (format!("m:{}", message.id), message.id.clone()));
        let row = Rect::new(rect.x + 24.0, y, (rect.width - 36.0).max(0.0), 24.0);
        ctx.push_clip(row);
        ctx.draw_semantic_icon(
            if state.ai_transcript.workbench.expanded_tools.contains(&id) {
                crate::SemanticIcon::ChevronDown
            } else {
                crate::SemanticIcon::ChevronRight
            },
            crate::Point::new(row.x, row.y + 5.0),
            12.0,
            colors.subtle_text,
        );
        draw_label(
            ctx,
            &title,
            row.x + 18.0,
            row.y + 12.0,
            12.0,
            colors.muted_text,
        );
        ctx.pop_clip();
        state.ai_transcript.hits.push(AiPanelHit {
            rect: row,
            action: AiPanelAction::ExpandTool(id.clone()),
        });
        y += 28.0;
        if !state.ai_transcript.workbench.expanded_tools.contains(&id) {
            continue;
        }
        for (key, source_id, label) in [
            (argument_key, None, "editor.ai_arguments"),
            result_key.map_or((String::new(), None, "editor.ai_result"), |(key, id)| {
                (key, Some(id), "editor.ai_result")
            }),
        ] {
            let Some(layout) = state
                .ai_transcript
                .cache
                .get(&key)
                .and_then(crate::MarkdownCache::layout)
            else {
                continue;
            };
            draw_label(ctx, &t(label), row.x, y + 10.0, 11.0, colors.subtle_text);
            let copy = Rect::new(rect.right() - 70.0, y, 58.0, 20.0);
            draw_action(ctx, copy, &t("editor.ai_copy"), false);
            state.ai_transcript.hits.push(AiPanelHit {
                rect: copy,
                action: source_id.clone().map_or_else(
                    || AiPanelAction::CopyArguments(id.clone()),
                    AiPanelAction::Copy,
                ),
            });
            y += 20.0;
            let origin = crate::Point::new(row.x, y);
            let viewport = Rect::new(
                row.x,
                y.max(content.y),
                row.width,
                (y + layout.height()).min(content.bottom()) - y.max(content.y),
            );
            if viewport.height > 0.0 {
                let selection = state
                    .ai_transcript
                    .selection
                    .as_ref()
                    .filter(|selection| selection.cache_key == key)
                    .map(|selection| selection.range);
                layout.render_selected(ctx, origin, viewport, selection);
                if let Some(message_id) = source_id {
                    state.ai_transcript.markdown_hits.push(AiMarkdownHit {
                        message_id,
                        cache_key: key,
                        origin,
                        viewport,
                    });
                }
            }
            y += layout.height() + 4.0;
        }
    }
}
