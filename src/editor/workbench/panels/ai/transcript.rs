//! 统一时间线的可见绘制；Markdown缓存不替代原文或工具所有者。
use super::*;
use crate::editor::workbench::state::ai::{AiMarkdownHit, AiPanelAction, AiPanelHit};
use crate::editor::workbench::{EditorAiRole, EditorAiToolState};
use crate::layout::scrollbar::VerticalScrollMetrics;
#[path = "card_title.rs"]
mod card_title;
#[path = "layout.rs"]
mod layout;
#[path = "reasoning.rs"]
mod reasoning;
#[path = "tool_header.rs"]
mod tool_header;
#[path = "turn_card.rs"]
mod turn_card;
pub(in crate::editor::workbench) fn rect(panel: Rect) -> Rect {
    geometry::transcript_rect(panel)
}
pub(in crate::editor::workbench) fn scrollbar(
    state: &EditorWorkbenchState,
    bounds: Rect,
) -> Option<VerticalScrollMetrics> {
    VerticalScrollMetrics::new(
        Rect::new(bounds.right() - 8.0, bounds.y, 7.0, bounds.height),
        bounds.height + state.ai_transcript.max_offset,
        state.ai_transcript.max_offset - state.ai_transcript.offset_from_bottom,
    )
}
pub(super) fn render(ctx: &mut UIRenderContext, panel: Rect, state: &mut EditorWorkbenchState) {
    let bounds = rect(panel);
    state.ai_transcript.hits.clear();
    state.ai_transcript.markdown_hits.clear();
    if bounds.height <= 0.0 {
        return;
    }
    if state.ai_model.messages.iter().all(|message| {
        message.id == "welcome"
            || (message.text.trim().is_empty() && message.tool_call_ids.is_empty())
    }) && state.ai_model.tools.is_empty()
        && state.ai_model.proposals.is_empty()
    {
        empty::render(ctx, panel, state);
        return;
    }
    let colors = editor_colors(&ctx.theme);
    let cards = layout::prepare(ctx, bounds, state);
    let offset = state.ai_transcript.max_offset - state.ai_transcript.offset_from_bottom;
    let content = Rect::new(
        bounds.x,
        bounds.y,
        (bounds.width - 12.0).max(0.0),
        bounds.height,
    );
    ctx.push_clip(content);
    for card in cards {
        let card_rect = Rect::new(
            content.x + card.x,
            content.y + card.y - offset,
            card.width,
            card.height,
        );
        if card_rect.bottom() < content.y {
            continue;
        }
        if card_rect.y > content.bottom() {
            break;
        }
        if let layout::CardKind::Turn(index) = card.kind {
            turn_card::render(ctx, card_rect, content, state, index);
            continue;
        }
        let role = match card.kind {
            layout::CardKind::Message(i) => Some(state.ai_model.messages[i].role),
            _ => None,
        };
        let background = match role {
            Some(EditorAiRole::User) => colors.active_surface,
            Some(EditorAiRole::Assistant) if reasoning::is_reasoning(card.kind, state) => {
                colors.muted_surface
            }
            Some(EditorAiRole::Assistant) => colors.surface,
            _ => colors.muted_surface,
        };
        draw_panel_block(ctx, card_rect, 9.0, background);
        if role != Some(EditorAiRole::Assistant) || reasoning::is_reasoning(card.kind, state) {
            draw_panel_outline(ctx, card_rect, 9.0, 1.0, colors.border);
        }
        ctx.push_clip(card_rect);
        let (title, copy_id, title_color) = card_title::title(ctx, state, card.kind);
        let copy_action = if let layout::CardKind::Arguments(index) = card.kind {
            Some(AiPanelAction::CopyArguments(
                state.ai_model.tools[index].id.clone(),
            ))
        } else {
            copy_id.clone().map(AiPanelAction::Copy)
        };
        let title_x = reasoning::render_header(ctx, card_rect, state, card.kind);
        let title_width = ((card_rect.width
            - if tool_header::has_details(card.kind, state) {
                136.0
            } else if copy_action.is_some() {
                84.0
            } else {
                24.0
            })
            - (title_x - 12.0))
            .max(0.0);
        ctx.push_clip(Rect::new(
            card_rect.x + title_x,
            card_rect.y,
            title_width,
            28.0,
        ));
        draw_label(
            ctx,
            &title,
            card_rect.x + title_x,
            card_rect.y + 16.0,
            12.0,
            title_color,
        );
        ctx.pop_clip();
        if let Some(action) = copy_action {
            let copy = Rect::new(card_rect.right() - 60.0, card_rect.y + 4.0, 48.0, 24.0);
            draw_action(ctx, copy, &t("editor.ai_copy"), false);
            state
                .ai_transcript
                .hits
                .push(AiPanelHit { rect: copy, action });
        }
        let origin = crate::core::Point::new(card_rect.x + 12.0, card_rect.y + 32.0);
        let viewport = Rect::new(
            card_rect.x + 12.0,
            card_rect.y + 32.0,
            (card_rect.width - 24.0).max(0.0),
            (card_rect.height - 38.0).max(0.0),
        );
        if !reasoning::is_collapsed(card.kind, state)
            && let Some(markdown) = state
                .ai_transcript
                .cache
                .get(&card.key)
                .and_then(crate::MarkdownCache::layout)
        {
            let selection = state
                .ai_transcript
                .selection
                .as_ref()
                .filter(|selection| selection.cache_key == card.key)
                .map(|selection| selection.range);
            markdown.render_selected(ctx, origin, viewport, selection);
            if let Some(id) = copy_id {
                state.ai_transcript.markdown_hits.push(AiMarkdownHit {
                    message_id: id,
                    cache_key: card.key.clone(),
                    origin,
                    viewport,
                });
            }
        }
        if let layout::CardKind::Proposal(i) = card.kind {
            let proposal = &state.ai_model.proposals[i];
            if !proposal.approved {
                for (column, action, label) in [
                    (
                        0,
                        AiPanelAction::Approve(proposal.id.clone()),
                        "editor.ai_approve",
                    ),
                    (
                        1,
                        AiPanelAction::Reject(proposal.id.clone()),
                        "editor.ai_reject",
                    ),
                ] {
                    let button = Rect::new(
                        card_rect.x + 12.0 + column as f32 * 80.0,
                        card_rect.bottom() - 30.0,
                        74.0,
                        24.0,
                    );
                    draw_action(ctx, button, &t(label), column == 0);
                    state.ai_transcript.hits.push(AiPanelHit {
                        rect: button,
                        action,
                    });
                }
            }
        }
        tool_header::render(ctx, card_rect, state, card.kind);
        ctx.pop_clip();
    }
    ctx.pop_clip();
    if let Some(metrics) = scrollbar(state, bounds) {
        draw_panel_block(ctx, metrics.track, 3.0, colors.muted_surface);
        draw_panel_block(ctx, metrics.thumb, 3.0, colors.border);
    }
}

#[cfg(test)]
#[path = "reasoning_tests.rs"]
mod reasoning_tests;
