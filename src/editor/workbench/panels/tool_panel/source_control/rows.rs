//! 可见SCM文件行与hover动作，只处理呈现与命中投影。
use super::*;
use crate::core::{Point, UIRenderContext};
use crate::editor::workbench::panels::{draw_label, draw_panel_block, editor_colors};
use crate::editor::workbench::state::tool_panel::EditorToolPanelSession;
pub(super) fn render(
    ctx: &mut UIRenderContext,
    session: &mut EditorToolPanelSession,
    layout: &ToolPanelLayout,
    bounds: Rect,
) {
    let [m11, m12, m13, m21, m22, m23] = ctx.get_transform_matrix();
    let parent = crate::Transform2D {
        m11,
        m12,
        m13,
        m21,
        m22,
        m23,
    };
    session.scm_actions.configure_projection(
        &session.model,
        bounds,
        session.scroll_y,
        parent,
        Some(layout),
    );
    let colors = editor_colors(&ctx.theme);
    for (table_id, index, bounds) in visible_rows(layout) {
        if bounds.bottom() <= layout.content_clip.y || bounds.y >= layout.content_clip.bottom() {
            continue;
        }
        let Some(table) = session
            .model
            .sections
            .iter()
            .flat_map(|s| &s.items)
            .find_map(|item| {
                if let EditorToolPanelItem::Table(table) = item
                    && table.id == *table_id
                {
                    Some(table)
                } else {
                    None
                }
            })
        else {
            continue;
        };
        let Some(row) = table.rows.get(*index) else {
            continue;
        };
        let selected = table.selection.selected_rows.contains(&row.id);
        let hover = session
            .hover_point
            .is_some_and(|point| bounds.contains(point));
        if selected || hover {
            draw_panel_block(
                ctx,
                *bounds,
                0.,
                if selected {
                    colors.active_surface
                } else {
                    colors.hover_surface
                },
            );
        }
        let path = row
            .cells
            .get(&EditorToolColumnId::from("path"))
            .map(String::as_str)
            .unwrap_or(row.id.as_str());
        let (directory, name) = path.rsplit_once('/').unwrap_or(("", path));
        let key = crate::file_icon_key(path, false, false, ctx.theme.colors.text_primary[0] < 0.5);
        let _ = ctx.draw_icon_key(
            &key,
            Point::new(bounds.x + 24., bounds.y + 4.),
            16.,
            colors.text,
        );
        let available = (bounds.width - 106.).max(0.);
        let name_width = ctx.measure_text(name, 13.).min(available);
        ctx.push_clip(Rect::new(
            bounds.x + 46.,
            bounds.y,
            name_width,
            bounds.height,
        ));
        draw_label(ctx, name, bounds.x + 46., bounds.y + 12., 13., colors.text);
        ctx.pop_clip();
        ctx.push_clip(Rect::new(
            bounds.x + 52. + name_width,
            bounds.y,
            (available - name_width - 6.).max(0.),
            bounds.height,
        ));
        draw_label(
            ctx,
            directory,
            bounds.x + 52. + name_width,
            bounds.y + 12.,
            11.,
            colors.muted_text,
        );
        ctx.pop_clip();
        let status = row
            .cells
            .get(&EditorToolColumnId::from("status"))
            .map(String::as_str)
            .unwrap_or("");
        let status = if status == "??" {
            "U"
        } else if table_id.as_str() == "staged" {
            status.get(..1).unwrap_or("")
        } else {
            status.get(1..2).unwrap_or(status)
        };
        let status_color = if status == "D" || table_id.as_str() == "conflicts" {
            ctx.theme.colors.error
        } else if matches!(status, "A" | "U") {
            ctx.theme.colors.success
        } else {
            ctx.theme.colors.warning
        };
        draw_label(
            ctx,
            status,
            bounds.right() - 52.,
            bounds.y + 12.,
            12.,
            status_color,
        );
    }
    let hovered_row = layout
        .table_rows
        .iter()
        .find(|(_, _, bounds)| {
            session
                .hover_point
                .is_some_and(|point| bounds.contains(point))
        })
        .and_then(|(id, index, _)| {
            session
                .model
                .sections
                .iter()
                .flat_map(|section| &section.items)
                .find_map(|item| {
                    if let EditorToolPanelItem::Table(table) = item
                        && table.id == *id
                    {
                        table.rows.get(*index).map(|row| (id, &row.id))
                    } else {
                        None
                    }
                })
        });
    session
        .scm_actions
        .paint(ctx, layout, hovered_row, session.hover_point);
}

/// 仅消费原build按y递增、统一24px的行序列；用标准切片分区，不另算行几何。
fn visible_rows(layout: &ToolPanelLayout) -> &[(EditorToolTableId, usize, Rect)] {
    let rows = &layout.table_rows;
    let clip = layout.content_clip;
    // 非有限投影保原全扫描/逐行剔除，不为这一优化扩大数值域合同。
    if !clip.y.is_finite()
        || !clip.bottom().is_finite()
        || clip.height < 0.0
        || [rows.first(), rows.last()]
            .into_iter()
            .flatten()
            .any(|(_, _, rect)| !rect.y.is_finite() || !rect.bottom().is_finite())
    {
        return rows;
    }
    let first = rows.partition_point(|(_, _, rect)| rect.bottom() <= clip.y);
    let count = rows[first..].partition_point(|(_, _, rect)| rect.y < clip.bottom());
    &rows[first..first + count]
}

#[cfg(test)]
#[path = "rows/visible_range_tests.rs"]
mod visible_range_tests;
