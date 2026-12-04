//! 行内Input覆盖实际Tree文本范围，布局/命中/焦点注册共享同一几何。
use super::*;
pub(in crate::editor::workbench) fn configure(
    browser: &mut ProjectBrowserState,
    body: Rect,
    parent: Transform2D,
) -> bool {
    let Some(edit) = &mut browser.inline else {
        return false;
    };
    browser.explorer.size = (body.width, body.height);
    let Some(row) = browser.explorer.row_content_rect(&edit.row) else {
        return false;
    };
    let colors = theme::editor_colors(&crate::current_theme());
    edit.input.size = (row.width, row.height);
    edit.input
        .transform_mut()
        .set_position(body.x + row.x, body.y + row.y);
    edit.input.update_transform(&parent);
    edit.input.config.variant = InputVariant::Outlined;
    edit.input.config.disabled = edit.submitted;
    edit.input.config.style = Some(
        StyleProps::new()
            .size(row.width, row.height)
            .font_size(13.0)
            .padding(2.0)
            .background(colors.surface)
            .color(colors.text)
            .border_radius(0.0)
            .border_width(1.0)
            .border_color(if edit.error.is_some() {
                [0.9, 0.2, 0.2, 1.0]
            } else {
                colors.accent
            }),
    );
    true
}
pub(in crate::editor::workbench) fn render(
    ctx: &mut UIRenderContext,
    browser: &mut ProjectBrowserState,
    body: Rect,
) {
    let (x, y) = ctx.get_current_transform();
    let parent = Transform2D {
        m13: x,
        m23: y,
        ..Transform2D::identity()
    };
    if !configure(browser, body, parent) {
        return;
    }
    ctx.push_clip(body);
    if let Some(edit) = &mut browser.inline {
        edit.input.render(ctx);
        if let Some(error) = &edit.error {
            let row = browser
                .explorer
                .row_content_rect(&edit.row)
                .expect("已配置命名行");
            let rect = Rect::new(body.x + row.x, body.y + row.bottom(), row.width, 24.0);
            crate::editor::workbench::panels::drawing::draw_panel_block(
                ctx,
                rect,
                0.0,
                ctx.theme.colors.bg_elevated,
            );
            crate::editor::workbench::panels::drawing::draw_label(
                ctx,
                error,
                rect.x + 4.0,
                rect.y + 12.0,
                11.0,
                [0.95, 0.3, 0.3, 1.0],
            );
        }
    }
    ctx.pop_clip();
}
