//! 持久输入、表格和诊断行呈现。
use super::ToolPanelLayout;
use crate::core::UIRenderContext;
use crate::core::component::Component;
use crate::core::transform::Transform2D;
use crate::editor::workbench::host::*;
use crate::editor::workbench::panels::{draw_label, draw_panel_block, draw_rule, editor_colors};
use crate::{InputVariant, StyleProps};
pub(super) fn render_inputs(
    ctx: &mut UIRenderContext,
    session: &mut crate::editor::workbench::state::tool_panel::EditorToolPanelSession,
    layout: &ToolPanelLayout,
) {
    let colors = editor_colors(&ctx.theme);
    for (value_id, bounds) in &layout.input_rects {
        let invalid = session.invalid_numbers.contains(value_id);
        let Some(input) = session.inputs.get_mut(value_id) else {
            continue;
        };
        input.size = (bounds.width, bounds.height);
        input.transform_mut().set_position(bounds.x, bounds.y);
        input.config.variant = InputVariant::Outlined;
        input.config.style = Some(
            StyleProps::new()
                .size(bounds.width, bounds.height)
                .font_size(
                    if session.model.presentation == EditorToolPanelPresentation::SourceControl {
                        13.0
                    } else {
                        11.0
                    },
                )
                .background(colors.surface)
                .border_color(if invalid {
                    ctx.theme.colors.error
                } else if input.focused {
                    colors.accent
                } else {
                    colors.border
                })
                .border_width(1.0)
                .border_radius(
                    if session.model.presentation == EditorToolPanelPresentation::SourceControl {
                        2.0
                    } else {
                        5.0
                    },
                ),
        );
        input.update_transform(&Transform2D::identity());
        if session.model.presentation == EditorToolPanelPresentation::SourceControl {
            ctx.push_clip(if value_id.as_str() == "message" {
                layout.header
            } else {
                layout.content_clip
            });
        }
        Component::render(input, ctx);
        if session.model.presentation == EditorToolPanelPresentation::SourceControl {
            ctx.pop_clip();
        }
    }
}

pub(super) fn render_tables(
    ctx: &mut UIRenderContext,
    session: &crate::editor::workbench::state::tool_panel::EditorToolPanelSession,
    layout: &ToolPanelLayout,
) {
    let colors = editor_colors(&ctx.theme);
    for (section, item, bounds) in &layout.table_headers {
        let Some(EditorToolPanelItem::Table(table)) = session
            .model
            .sections
            .get(*section)
            .and_then(|section| section.items.get(*item))
        else {
            continue;
        };
        draw_panel_block(ctx, *bounds, 4.0, colors.muted_surface);
        let width = bounds.width / table.columns.len().max(1) as f32;
        for (index, column) in table.columns.iter().enumerate() {
            draw_label(
                ctx,
                &column.label,
                bounds.x + index as f32 * width + 6.0,
                bounds.y + 14.0,
                10.0,
                colors.muted_text,
            );
        }
    }
    for (table_id, row_index, bounds) in &layout.table_rows {
        let Some(table) = session
            .model
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .find_map(|item| match item {
                EditorToolPanelItem::Table(table) if table.id == *table_id => Some(table),
                _ => None,
            })
        else {
            continue;
        };
        let Some(row) = table.rows.get(*row_index) else {
            continue;
        };
        let selected = table.selection.selected_rows.contains(&row.id);
        if selected {
            draw_panel_block(ctx, *bounds, 3.0, colors.active_surface);
        }
        let width = bounds.width / table.columns.len().max(1) as f32;
        for (index, column) in table.columns.iter().enumerate() {
            let text = row.cells.get(&column.id).map(String::as_str).unwrap_or("");
            draw_label(
                ctx,
                text,
                bounds.x + index as f32 * width + 6.0,
                bounds.y + 13.0,
                10.0,
                if row.enabled {
                    colors.text
                } else {
                    colors.subtle_text
                },
            );
        }
        draw_rule(ctx, bounds.x, bounds.bottom() - 1.0, bounds.width);
    }
}

pub(super) fn render_diagnostics(
    ctx: &mut UIRenderContext,
    session: &crate::editor::workbench::state::tool_panel::EditorToolPanelSession,
    layout: &ToolPanelLayout,
) {
    let colors = editor_colors(&ctx.theme);
    for (section, item, diagnostic, bounds) in &layout.diagnostic_rows {
        let Some(EditorToolPanelItem::Diagnostics(items)) = session
            .model
            .sections
            .get(*section)
            .and_then(|section| section.items.get(*item))
        else {
            continue;
        };
        let Some(item) = items.get(*diagnostic) else {
            continue;
        };
        let color = match item.severity {
            EditorToolDiagnosticSeverity::Information => colors.accent,
            EditorToolDiagnosticSeverity::Warning => colors.warning,
            EditorToolDiagnosticSeverity::Error => ctx.theme.colors.error,
        };
        draw_panel_block(ctx, *bounds, 4.0, colors.muted_surface);
        draw_label(ctx, &item.code, bounds.x + 7.0, bounds.y + 12.0, 9.0, color);
        draw_label(
            ctx,
            &item.message,
            bounds.x + 7.0,
            bounds.y + 29.0,
            10.0,
            colors.text,
        );
    }
}
