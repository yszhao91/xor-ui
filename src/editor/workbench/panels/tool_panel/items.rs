//! 工具正文的只读内容、字段与任务呈现。
use super::{ToolPanelLayout, layout};
use crate::core::{Rect, UIRenderContext};
use crate::editor::workbench::host::*;
use crate::editor::workbench::panels::{
    draw_label, draw_panel_block, draw_panel_outline, draw_rule, editor_colors,
};
pub(super) fn render_items(
    ctx: &mut UIRenderContext,
    session: &mut crate::editor::workbench::state::tool_panel::EditorToolPanelSession,
    panel_layout: &ToolPanelLayout,
) {
    let colors = editor_colors(&ctx.theme);
    for (section_index, item_index, bounds) in &panel_layout.items {
        let Some(item) = session
            .model
            .sections
            .get(*section_index)
            .and_then(|section| section.items.get(*item_index))
        else {
            continue;
        };
        match item {
            EditorToolPanelItem::ReadOnlyText(text) => {
                let color = match text.style {
                    EditorToolTextStyle::Plain | EditorToolTextStyle::Monospace => colors.text,
                    EditorToolTextStyle::Muted => colors.muted_text,
                };
                if !text.label.is_empty() {
                    draw_label(
                        ctx,
                        &text.label,
                        bounds.x + 4.0,
                        bounds.y + 12.0,
                        10.0,
                        colors.subtle_text,
                    );
                }
                draw_label(
                    ctx,
                    &text.text,
                    bounds.x + 4.0,
                    bounds.y + 31.0,
                    11.0,
                    color,
                );
            }
            EditorToolPanelItem::Field(field) => {
                let label_y = if bounds.width < 360.0 {
                    bounds.y + 13.0
                } else {
                    bounds.y + 20.0
                };
                draw_label(
                    ctx,
                    &field.label,
                    bounds.x + 4.0,
                    label_y,
                    11.0,
                    colors.text,
                );
                render_non_input_field(ctx, field, *bounds);
            }
            EditorToolPanelItem::Task(task) => render_task(ctx, task, *bounds),
            _ => {}
        }
        draw_rule(ctx, bounds.x, bounds.bottom() - 1.0, bounds.width);
    }
    super::controls::render_inputs(ctx, session, panel_layout);
    super::controls::render_tables(ctx, session, panel_layout);
    super::controls::render_diagnostics(ctx, session, panel_layout);
}

fn render_non_input_field(ctx: &mut UIRenderContext, field: &EditorToolField, bounds: Rect) {
    let colors = editor_colors(&ctx.theme);
    let control = layout::field_control_rect(bounds);
    match &field.kind {
        EditorToolFieldKind::Enumeration(config) => {
            draw_panel_block(ctx, control, 5.0, colors.surface);
            draw_panel_outline(ctx, control, 5.0, 1.0, colors.border);
            let selected = match &field.value {
                Some(EditorToolValue::Enumeration(value)) => config
                    .options
                    .iter()
                    .find(|option| option.value == *value)
                    .map(|option| option.label.as_str())
                    .unwrap_or(value),
                _ => "",
            };
            draw_label(
                ctx,
                selected,
                control.x + 9.0,
                control.y + 17.0,
                11.0,
                colors.text,
            );
            draw_label(
                ctx,
                "v",
                control.right() - 16.0,
                control.y + 17.0,
                10.0,
                colors.subtle_text,
            );
        }
        EditorToolFieldKind::Boolean => {
            let active = matches!(field.value, Some(EditorToolValue::Boolean(true)));
            let track = Rect::new(control.right() - 40.0, control.y + 8.0, 36.0, 18.0);
            draw_panel_block(
                ctx,
                track,
                9.0,
                if active {
                    colors.accent
                } else {
                    colors.muted_surface
                },
            );
            let knob_x = if active {
                track.right() - 16.0
            } else {
                track.x + 2.0
            };
            draw_panel_block(
                ctx,
                Rect::new(knob_x, track.y + 2.0, 14.0, 14.0),
                7.0,
                colors.text,
            );
        }
        _ => {}
    }
}

fn render_task(ctx: &mut UIRenderContext, task: &EditorToolTask, bounds: Rect) {
    let colors = editor_colors(&ctx.theme);
    let state_color = match task.state {
        EditorToolTaskState::Running => colors.accent,
        EditorToolTaskState::Succeeded => colors.accent,
        EditorToolTaskState::Failed => ctx.theme.colors.error,
        EditorToolTaskState::Cancelled => colors.warning,
    };
    draw_panel_block(ctx, bounds, 5.0, colors.muted_surface);
    draw_label(
        ctx,
        &task.label,
        bounds.x + 8.0,
        bounds.y + 15.0,
        11.0,
        colors.text,
    );
    draw_label(
        ctx,
        &task.message,
        bounds.x + 8.0,
        bounds.y + 34.0,
        10.0,
        colors.muted_text,
    );
    let track = Rect::new(
        bounds.x + 8.0,
        bounds.bottom() - 17.0,
        (bounds.width - 16.0).max(1.0),
        6.0,
    );
    draw_panel_block(ctx, track, 3.0, colors.surface);
    let fraction = task.progress.unwrap_or(0.32).clamp(0.0, 1.0);
    draw_panel_block(
        ctx,
        Rect::new(track.x, track.y, track.width * fraction, track.height),
        3.0,
        state_color,
    );
}
