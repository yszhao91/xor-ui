//! 源码管理专用列表：文件主题、24px行、hover操作及紧凑提交区。
use super::*;
use crate::core::{Point, UIRenderContext};
use crate::editor::workbench::panels::{draw_label, draw_panel_block, editor_colors};
use crate::editor::workbench::state::tool_panel::EditorToolPanelSession;

pub(in crate::editor::workbench::panels::tool_panel) fn render(
    ctx: &mut UIRenderContext,
    rect: Rect,
    session: &mut EditorToolPanelSession,
) {
    let colors = editor_colors(&ctx.theme);
    let mut layout = build(rect, &session.model, session.scroll_y);
    if session.scroll_y > layout.max_scroll {
        session.scroll_y = layout.max_scroll;
        layout = build(rect, &session.model, session.scroll_y);
    }
    ctx.push_clip(Rect::new(
        layout.header.x,
        layout.header.y,
        (layout.header.width - 30.).max(0.),
        25.,
    ));
    icon(
        ctx,
        "git-branch",
        layout.header.x,
        layout.header.y + 3.,
        colors.muted_text,
    );
    draw_label(
        ctx,
        &session.model.summary,
        layout.header.x + 22.,
        layout.header.y + 13.,
        12.,
        colors.muted_text,
    );
    ctx.pop_clip();
    super::super::controls::render_inputs(ctx, session, &layout);
    if let Some(error) = session
        .model
        .sections
        .iter()
        .filter(|section| section.id.as_str() == "commit")
        .flat_map(|section| &section.items)
        .find_map(|item| {
            if let EditorToolPanelItem::ReadOnlyText(text) = item {
                Some(text)
            } else {
                None
            }
        })
    {
        let area = Rect::new(
            layout.header.x,
            layout.header.bottom() - 28.,
            layout.header.width,
            26.,
        );
        let color = ctx.theme.colors.error;
        ctx.push_clip(area);
        draw_label(ctx, &error.text, area.x, area.y + 13., 11., color);
        ctx.pop_clip();
    }
    for (id, bounds) in &layout.actions {
        let Some(action) = session
            .model
            .actions
            .iter()
            .find(|a| a.id == *id && a.visible)
        else {
            continue;
        };
        ctx.push_clip(if matches!(id.as_str(), "checkout" | "create") {
            layout.content_clip
        } else {
            layout.header
        });
        // 每个原动作只在自身命中矩形内绘制，窄栏不能覆盖相邻动作。
        ctx.push_clip(*bounds);
        let active = action.enabled;
        if id.as_str() == "refresh" {
            if session
                .hover_point
                .is_some_and(|point| bounds.contains(point))
            {
                draw_panel_block(ctx, *bounds, 3., colors.hover_surface);
            }
            icon(
                ctx,
                "refresh",
                bounds.x + 3.,
                bounds.y + 3.,
                if active {
                    colors.text
                } else {
                    colors.muted_text
                },
            );
        } else {
            let foreground = if active {
                ctx.theme.colors.text_on_primary
            } else {
                colors.muted_text
            };
            draw_panel_block(
                ctx,
                *bounds,
                2.,
                if active {
                    colors.accent
                } else {
                    colors.muted_surface
                },
            );
            let label = crate::core::text_fit::fit_text(
                ctx,
                &action.label,
                (bounds.width - 30.).max(0.),
                12.,
            );
            let width = ctx.measure_text(&label, 12.);
            let left = bounds.x + ((bounds.width - width - 20.) / 2.).max(4.);
            icon(
                ctx,
                if matches!(id.as_str(), "commit" | "checkout") {
                    "check"
                } else {
                    "add"
                },
                left,
                bounds.y + 5.,
                foreground,
            );
            draw_label(ctx, &label, left + 22., bounds.y + 14., 12., foreground);
        }
        ctx.pop_clip();
        ctx.pop_clip();
    }
    ctx.push_clip(layout.content_clip);
    for (id, bounds) in &layout.section_headers {
        let Some(section) = session.model.sections.iter().find(|s| s.id == *id) else {
            continue;
        };
        let hover = session
            .hover_point
            .is_some_and(|point| bounds.contains(point));
        if hover {
            draw_panel_block(ctx, *bounds, 0., colors.hover_surface);
        }
        icon(
            ctx,
            if section.collapsed {
                "chevron-right"
            } else {
                "chevron-down"
            },
            bounds.x + 5.,
            bounds.y + 6.,
            colors.text,
        );
        draw_label(
            ctx,
            &section.title,
            bounds.x + 26.,
            bounds.y + 14.,
            12.,
            colors.text,
        );
        if !section.collapsed
            && let Some(table) = section.items.iter().find_map(|item| {
                if let EditorToolPanelItem::Table(table) = item {
                    Some(table)
                } else {
                    None
                }
            })
            && table.rows.is_empty()
        {
            draw_label(
                ctx,
                &table.empty_message,
                bounds.x + 26.,
                bounds.bottom() + 12.,
                12.,
                colors.muted_text,
            );
        }
    }
    super::rows::render(ctx, session, &layout, rect);
    ctx.pop_clip();
    super::super::scrollbar::paint(ctx, &layout, session.scroll_y);
    super::tooltip::render(ctx, session, &layout);
}

pub(super) fn icon(ctx: &mut UIRenderContext, key: &str, x: f32, y: f32, color: [f32; 4]) {
    let _ = ctx.draw_icon_key(&format!("codicon:{key}"), Point::new(x, y), 16., color);
}
