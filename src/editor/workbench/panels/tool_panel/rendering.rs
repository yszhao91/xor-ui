//! 面板正文和固定操作区呈现。
use super::{ToolPanelLayout, layout};
use crate::core::{Rect, UIRenderContext};
use crate::editor::workbench::host::*;
use crate::editor::workbench::panels::{
    draw_label, draw_panel_block, draw_panel_outline, editor_colors,
};
use crate::editor::workbench::state::EditorWorkbenchState;
pub(in crate::editor::workbench::panels) fn render(
    panel_id: &str,
    ctx: &mut UIRenderContext,
    rect: Rect,
    state: &mut EditorWorkbenchState,
) {
    ctx.push_clip(rect);
    let colors = editor_colors(&ctx.theme);
    let Some(session) = state.tool_panel_sessions.get_mut(panel_id) else {
        ctx.pop_clip();
        return;
    };
    if session.model.presentation == crate::EditorToolPanelPresentation::SourceControl {
        super::source_control::render(ctx, rect, session);
        ctx.pop_clip();
        return;
    }
    let mut panel_layout = layout::build(rect, &session.model, session.scroll_y);
    if session.scroll_y > panel_layout.max_scroll {
        session.scroll_y = panel_layout.max_scroll;
        panel_layout = layout::build(rect, &session.model, session.scroll_y);
    }
    draw_label(
        ctx,
        &session.model.title,
        panel_layout.header.x + 2.0,
        panel_layout.header.y + 15.0,
        14.0,
        colors.text,
    );
    if !session.model.summary.is_empty() {
        draw_label(
            ctx,
            &session.model.summary,
            panel_layout.header.x + 2.0,
            panel_layout.header.y + 35.0,
            10.0,
            colors.subtle_text,
        );
    }

    ctx.push_clip(panel_layout.content_clip);
    for (section_id, bounds) in &panel_layout.section_headers {
        let Some(section) = session
            .model
            .sections
            .iter()
            .find(|item| item.id == *section_id)
        else {
            continue;
        };
        draw_panel_block(ctx, *bounds, 5.0, colors.muted_surface);
        let marker = if section.collapsible {
            if section.collapsed { ">" } else { "v" }
        } else {
            ""
        };
        draw_label(
            ctx,
            marker,
            bounds.x + 8.0,
            bounds.y + 15.0,
            11.0,
            colors.muted_text,
        );
        draw_label(
            ctx,
            &section.title,
            bounds.x + 22.0,
            bounds.y + 15.0,
            12.0,
            colors.text,
        );
    }
    super::items::render_items(ctx, session, &panel_layout);
    ctx.pop_clip();
    super::scrollbar::paint(ctx, &panel_layout, session.scroll_y);
    render_actions(ctx, session, &panel_layout);
    ctx.pop_clip();
}

fn render_actions(
    ctx: &mut UIRenderContext,
    session: &crate::editor::workbench::state::tool_panel::EditorToolPanelSession,
    layout: &ToolPanelLayout,
) {
    let colors = editor_colors(&ctx.theme);
    for (action_id, bounds) in &layout.actions {
        let Some(action) = session
            .model
            .actions
            .iter()
            .find(|action| action.id == *action_id)
        else {
            continue;
        };
        let background = match action.style {
            EditorToolActionStyle::Primary if action.enabled => colors.accent,
            EditorToolActionStyle::Primary => colors.muted_surface,
            EditorToolActionStyle::Secondary => colors.surface,
        };
        draw_panel_block(ctx, *bounds, 5.0, background);
        draw_panel_outline(ctx, *bounds, 5.0, 1.0, colors.border);
        draw_label(
            ctx,
            &action.label,
            bounds.x + 10.0,
            bounds.y + 17.0,
            11.0,
            if action.enabled {
                colors.text
            } else {
                colors.subtle_text
            },
        );
    }
}
