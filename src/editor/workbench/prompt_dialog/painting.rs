//! 文本弹窗与操作按钮共用工作台主题和逻辑坐标。
use super::*;

impl WorkbenchTextPrompt {
    pub(super) fn paint(&mut self, ctx: &mut UIRenderContext) {
        if !self.open {
            return;
        }
        ctx.with_render_layer(RenderLayer::MODAL, |ctx| {
            let dialog = self.dialog_rect();
            ctx.fill_rounded_rect(
                Rect::new(0.0, 0.0, self.size.0, self.size.1),
                self.size.0,
                self.size.1,
                0.0,
                [0.02, 0.03, 0.05, 0.42],
            );
            let mut surface = StyledSurface::from_rect(dialog).style(
                StyleProps::new()
                    .size(dialog.width, dialog.height)
                    .background(ctx.theme.colors.bg_elevated)
                    .border_color(ctx.theme.colors.border_primary)
                    .border_width(1.0),
            );
            Component::render(&mut surface, ctx);
            let mut title = StyledText::new(self.title.clone())
                .position(dialog.x + 20.0, dialog.y + 28.0)
                .align(TextAlign::Left)
                .baseline(TextBaseline::Middle)
                .style(
                    StyleProps::new()
                        .font_size(15.0)
                        .color(ctx.theme.colors.text_primary),
                );
            Component::render(&mut title, ctx);
            Component::render(&mut self.input, ctx);
            let (cancel, ok) = self.action_rects();
            draw_button(ctx, cancel, &t("common.cancel"), false);
            draw_button(ctx, ok, &t("common.ok"), true);
        });
    }
}

fn draw_button(ctx: &mut UIRenderContext, rect: Rect, label: &str, primary: bool) {
    let background = if primary {
        ctx.theme.colors.primary
    } else {
        ctx.theme.colors.bg_container
    };
    ctx.fill_rounded_rect(rect, rect.width, rect.height, 5.0, background);
    ctx.draw_text(
        label,
        Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5),
        TextAlign::Center,
        TextBaseline::Middle,
        if primary {
            ctx.theme.colors.text_on_primary
        } else {
            ctx.theme.colors.text_primary
        },
        13.0,
    );
}
