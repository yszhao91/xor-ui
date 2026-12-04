//! 空会话以居中引导和真实任务入口呈现，点击仍只写入原 composer。
use super::*;
use crate::editor::workbench::state::ai::{AiPanelAction, AiPanelHit};

pub(in crate::editor::workbench) fn prompt(index: usize) -> String {
    t([
        "editor.ai_prompt_scene",
        "editor.ai_prompt_assets",
        "editor.ai_prompt_diagnostics",
    ][index.min(2)])
}

pub(in crate::editor::workbench) fn prompt_for_state(
    index: usize,
    state: &EditorWorkbenchState,
) -> String {
    if index == 0 && state.project_browser.enabled && !state.project_browser.scene_active {
        t("vscode.ai_prompt_project")
    } else {
        prompt(index)
    }
}
pub(super) fn render(ctx: &mut UIRenderContext, panel: Rect, state: &mut EditorWorkbenchState) {
    let bounds = transcript::rect(panel);
    let wide = bounds.width >= 520.0;
    let compact = wide && bounds.height < 150.0;
    let height = if compact {
        64.0
    } else if wide {
        200.0
    } else {
        236.0
    };
    let previous = state.ai_transcript.max_offset;
    state.ai_transcript.max_offset = (height - bounds.height).max(0.0);
    if let Some(top) = state.ai_transcript.workbench.restore_top.take() {
        state.ai_transcript.offset_from_bottom = state.ai_transcript.max_offset - top;
    } else if previous <= 0.0 && state.ai_transcript.max_offset > 0.0 {
        state.ai_transcript.offset_from_bottom = state.ai_transcript.max_offset;
    } else if state.ai_transcript.offset_from_bottom > 1.0 {
        state.ai_transcript.offset_from_bottom += state.ai_transcript.max_offset - previous;
    }
    state.ai_transcript.offset_from_bottom = state
        .ai_transcript
        .offset_from_bottom
        .clamp(0.0, state.ai_transcript.max_offset);
    let width = (bounds.width - 32.0).clamp(0.0, 620.0);
    let x = bounds.x + (bounds.width - width) / 2.0;
    let y = bounds.y + ((bounds.height - height) * 0.5).max(0.0)
        - (state.ai_transcript.max_offset - state.ai_transcript.offset_from_bottom);
    let colors = editor_colors(&ctx.theme);
    ctx.push_clip(bounds);
    let hero = if compact { 0.0 } else { 54.0 };
    if !compact {
        let badge = Rect::new(x + width / 2.0 - 24.0, y, 48.0, 48.0);
        ctx.draw_semantic_icon(
            crate::SemanticIcon::Chat,
            crate::Point::new(badge.x + 11.0, badge.y + 11.0),
            36.0,
            colors.muted_text,
        );
    }
    centered_label(
        ctx,
        Rect::new(x, y + hero, width, if compact { 24.0 } else { 30.0 }),
        &t("vscode.ai_welcome"),
        if compact { 15.0 } else { 16.0 },
        colors.text,
        true,
    );
    if !compact {
        centered_label(
            ctx,
            Rect::new(x, y + hero + 32.0, width, 24.0),
            &t("vscode.ai_accuracy"),
            12.0,
            colors.muted_text,
            false,
        );
    }
    for (index, (key, icon)) in [
        (
            if state.project_browser.enabled && !state.project_browser.scene_active {
                "vscode.ai_prompt_project_label"
            } else {
                "editor.ai_prompt_scene_label"
            },
            crate::SemanticIcon::Scene,
        ),
        ("editor.ai_prompt_assets_label", crate::SemanticIcon::Folder),
        (
            "editor.ai_prompt_diagnostics_label",
            crate::SemanticIcon::Info,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let row_height = 26.0;
        let rect = if wide {
            let item_width = ((width - 16.0) / 3.0).max(0.0);
            Rect::new(
                x + index as f32 * (item_width + 8.0),
                y + hero + if compact { 28.0 } else { 64.0 },
                item_width,
                row_height,
            )
        } else {
            Rect::new(x, y + hero + 64.0 + index as f32 * 30.0, width, row_height)
        };
        ctx.push_clip(rect);
        ctx.draw_semantic_icon(
            icon,
            crate::Point::new(rect.x + 14.0, rect.y + row_height / 2.0 - 8.0),
            16.0,
            colors.muted_text,
        );
        let label =
            crate::core::text_fit::fit_text(ctx, &t(key), (rect.width - 52.0).max(0.0), 13.0);
        draw_label(
            ctx,
            &label,
            rect.x + 40.0,
            rect.y + row_height / 2.0,
            13.0,
            colors.text,
        );
        ctx.pop_clip();
        state.ai_transcript.hits.push(AiPanelHit {
            rect,
            action: AiPanelAction::Prompt(index),
        });
    }
    ctx.pop_clip();
    if let Some(metrics) = transcript::scrollbar(state, bounds) {
        draw_panel_block(ctx, metrics.track, 3.0, colors.muted_surface);
        draw_panel_block(ctx, metrics.thumb, 3.0, colors.border);
    }
}

fn centered_label(
    ctx: &mut UIRenderContext,
    rect: Rect,
    text: &str,
    size: f32,
    color: [f32; 4],
    strong: bool,
) {
    let text = crate::core::text_fit::fit_text(ctx, text, rect.width, size);
    ctx.push_clip(rect);
    let mut label = crate::general::StyledText::new(text)
        .position(rect.x, rect.y)
        .baseline(crate::TextBaseline::Middle)
        .style(
            StyleProps::new()
                .size(rect.width, rect.height)
                .font_size(size)
                .color(color)
                .text_align(crate::TextAlign::Center)
                .font_weight(if strong {
                    crate::FontWeight::Semibold
                } else {
                    crate::FontWeight::Normal
                }),
        );
    Component::render(&mut label, ctx);
    ctx.pop_clip();
}
