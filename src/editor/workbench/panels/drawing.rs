//! 面板通用绘制原语。
use super::*;
pub(super) fn inset_rect(rect: Rect, inset: f32) -> Rect {
    layout::inset_rect(rect, inset)
}

pub(in crate::editor::workbench) fn draw_panel_block(
    ctx: &mut UIRenderContext,
    rect: Rect,
    radius: f32,
    color: [f32; 4],
) {
    let mut surface = StyledSurface::from_rect(rect).style(
        StyleProps::new()
            .size(rect.width, rect.height)
            .background(color)
            .border_radius(radius),
    );
    Component::render(&mut surface, ctx);
}

pub(super) fn draw_rect(ctx: &mut UIRenderContext, rect: Rect, color: [f32; 4]) {
    draw_panel_block(ctx, rect, 0.0, color);
}

pub(super) fn draw_panel_outline(
    ctx: &mut UIRenderContext,
    rect: Rect,
    radius: f32,
    width: f32,
    color: [f32; 4],
) {
    let mut surface = StyledSurface::from_rect(rect).style(
        StyleProps::new()
            .size(rect.width, rect.height)
            .border_radius(radius)
            .border_width(width)
            .border_color(color),
    );
    Component::render(&mut surface, ctx);
}

pub(super) fn draw_rule(ctx: &mut UIRenderContext, x: f32, y: f32, width: f32) {
    let colors = editor_colors(&ctx.theme);
    draw_rect(ctx, Rect::new(x, y, width, 1.0), colors.border);
}

pub(in crate::editor::workbench) fn draw_label(
    ctx: &mut UIRenderContext,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: [f32; 4],
) {
    let mut text = StyledText::new(text)
        .position(x, y)
        .style(StyleProps::new().color(color).font_size(size))
        .baseline(TextBaseline::Middle);
    Component::render(&mut text, ctx);
}

pub(super) fn draw_empty_panel(ctx: &mut UIRenderContext, rect: Rect, panel_id: &str) {
    let colors = editor_colors(&ctx.theme);
    let mut text = StyledText::new(format!("{} Panel", panel_id))
        .position(rect.x, rect.y + rect.height / 2.0 - 10.0)
        .style(
            StyleProps::new()
                .size(rect.width, 20.0)
                .color(colors.subtle_text)
                .font_size(14.0),
        )
        .align(TextAlign::Center)
        .baseline(TextBaseline::Middle);
    Component::render(&mut text, ctx);
}
