//! 原工作台品牌与顶栏表面绘制，不承载业务状态。
use super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn draw_rect(
        ctx: &mut UIRenderContext,
        rect: Rect,
        color: [f32; 4],
    ) {
        let mut surface = StyledSurface::from_rect(rect).style(
            StyleProps::new()
                .size(rect.width, rect.height)
                .background(color),
        );
        Component::render(&mut surface, ctx);
    }
    pub(in crate::editor::workbench) fn draw_menu_bar_base(
        &self,
        ctx: &mut UIRenderContext,
        rect: Rect,
    ) {
        let colors = theme::editor_colors(&ctx.theme);
        let brand_title = self.profile.brand_title;
        let brand_subtitle = self.profile.brand_subtitle;
        Self::draw_rect(ctx, rect, colors.menu_bar);
        Self::draw_rect(
            ctx,
            Rect::new(rect.x, rect.bottom() - 1.0, rect.width, 1.0),
            colors.border,
        );
        let brand_width = self.profile.brand_width.min(rect.width);
        let _ = ctx.draw_semantic_icon(
            crate::core::SemanticIcon::Scene,
            Point::new(rect.x + 12.0, rect.y + (rect.height - 18.0) / 2.0),
            18.0,
            colors.accent,
        );
        let title_rect = Rect::new(
            rect.x + 38.0,
            rect.y,
            (brand_width - 46.0).max(0.0),
            rect.height,
        );
        if self.profile.compact_shell {
            return;
        }
        let title_label = crate::core::text_fit::fit_text(ctx, brand_title, title_rect.width, 13.0);
        let mut title = StyledText::new(title_label)
            .position(title_rect.x, title_rect.y)
            .align(TextAlign::Left)
            .baseline(TextBaseline::Middle)
            .style(
                StyleProps::new()
                    .size(title_rect.width, title_rect.height)
                    .color(colors.text)
                    .font_size(13.0),
            );
        Component::render(&mut title, ctx);
        let subtitle_x = rect.x + self.profile.brand_width - 84.0;
        // 狭窄品牌槽只显示产品名，不能让副标题与产品名、菜单互相覆盖。
        if brand_subtitle.is_empty()
            || subtitle_x < title_rect.x + 8.0 + ctx.measure_text(brand_title, 13.0)
        {
            return;
        }
        let mut edition = StyledText::new(brand_subtitle)
            .position(subtitle_x, rect.y + rect.height / 2.0)
            .baseline(TextBaseline::Middle)
            .style(StyleProps::new().color(colors.subtle_text).font_size(9.0));
        Component::render(&mut edition, ctx);
    }
}
