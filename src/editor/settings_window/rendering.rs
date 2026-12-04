//! 原生设置窗口的无状态绘制。

use super::*;
use crate::{Point, TextAlign, TextBaseline};

pub(super) fn render(window: &mut EditorSettingsWindow, ctx: &mut UIRenderContext) {
    if window.settings_page() {
        super::settings_render::render(window, ctx);
        return;
    }
    let theme = ctx.theme.clone();
    let bounds = window.local_bounds();
    ctx.fill_rounded_rect(
        bounds,
        bounds.width,
        bounds.height,
        0.0,
        theme.colors.bg_base,
    );
    ctx.draw_text(
        &window.title(),
        Point::new(20.0, 28.0),
        TextAlign::Left,
        TextBaseline::Middle,
        theme.colors.text_primary,
        17.0,
    );
    ctx.draw_line(
        Point::new(0.0, 52.0),
        Point::new(bounds.width, 52.0),
        1.0,
        theme.colors.border_secondary,
    );
    Component::render(&mut window.inspector, ctx);
    window.render_secret(ctx);
    window.render_leading_choice(ctx);
    ctx.draw_line(
        Point::new(0.0, bounds.height - 58.0),
        Point::new(bounds.width, bounds.height - 58.0),
        1.0,
        theme.colors.border_secondary,
    );
    window.actions.render(ctx);
    if let Some(message) = &window.feedback {
        ctx.draw_text(
            message,
            Point::new(20.0, bounds.height - 78.0),
            TextAlign::Left,
            TextBaseline::Middle,
            theme.colors.text_primary,
            12.0,
        );
    }
}

pub(super) fn draw_button(ctx: &mut UIRenderContext, rect: Rect, label: &str, primary: bool) {
    let background = if primary {
        ctx.theme.colors.primary
    } else {
        ctx.theme.colors.bg_elevated
    };
    ctx.fill_rounded_rect(rect, rect.width, rect.height, 5.0, background);
    ctx.stroke_rounded_rect(rect, 5.0, 1.0, ctx.theme.colors.border, None);
    ctx.draw_text(
        label,
        Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0),
        TextAlign::Center,
        TextBaseline::Middle,
        if primary {
            ctx.theme.colors.text_on_primary
        } else {
            ctx.theme.colors.text_primary
        },
        12.0,
    );
}
