//! 工具库主题层级：分类胶囊、紧凑图标卡片和固定提示区。
use super::*;
use crate::core::{TextAlign, TextBaseline, t};

fn text(ctx: &mut UIRenderContext, value: &str, rect: Rect, size: f32, color: [f32; 4]) {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    ctx.push_clip(rect);
    let fitted = crate::core::text_fit::fit_text(ctx, value, rect.width, size);
    ctx.draw_text(
        &fitted,
        Point::new(rect.x, rect.y + rect.height / 2.0),
        TextAlign::Left,
        TextBaseline::Middle,
        color,
        size,
    );
    ctx.pop_clip();
}
impl CommandShelf {
    pub(super) fn render_shelf(&mut self, ctx: &mut UIRenderContext) {
        let layout = self.shelf_layout();
        self.offset = self.offset.clamp(
            0.0,
            (layout.content_height - layout.viewport.height).max(0.0),
        );
        let colors = ctx.theme.colors.clone();
        ctx.push_clip(self.local_bounds());
        text(
            ctx,
            &t("workspace.tools"),
            Rect::new(12.0, 3.0, self.size.0 - 24.0, 24.0),
            13.0,
            colors.text_primary,
        );
        text(
            ctx,
            &self.context,
            Rect::new(12.0, 27.0, self.size.0 - 24.0, 18.0),
            11.0,
            colors.text_secondary,
        );
        self.search.render(ctx);
        for (category, rect) in &layout.categories {
            let active = &self.category == category;
            let hovered = matches!(&self.hovered_category,
                Some(geometry::Hit::Category(value)) if value == category);
            let pressed = matches!(&self.pressed,
                Some(geometry::Hit::Category(value)) if value == category);
            ctx.fill_rounded_rect(
                *rect,
                rect.width,
                rect.height,
                4.0,
                if pressed {
                    colors.component_active
                } else if hovered {
                    colors.component_hover
                } else if active {
                    colors.primary_bg
                } else {
                    colors.component
                },
            );
            let label = category.clone().unwrap_or_else(|| t("workspace.tools_all"));
            text(
                ctx,
                &label,
                Rect::new(
                    rect.x + 8.0,
                    rect.y,
                    (rect.width - 16.0).max(0.0),
                    rect.height,
                ),
                12.0,
                if active {
                    colors.primary
                } else if hovered || pressed {
                    colors.text_primary
                } else {
                    colors.text_secondary
                },
            );
        }
        ctx.push_clip(layout.viewport);
        self.configure_content(&layout);
        Component::render(&mut self.content.get_mut().toolbar, ctx);
        if self.matching_indices().is_empty() {
            text(
                ctx,
                &t("workspace.tools_empty"),
                Rect::new(12.0, layout.viewport.y + 24.0, self.size.0 - 32.0, 24.0),
                12.0,
                colors.text_secondary,
            );
        }
        ctx.pop_clip();
        CollectionScrollbar::paint(
            ctx,
            CollectionScrollbar::metrics(layout.viewport, layout.content_height, self.offset),
        );
        let footer = Rect::new(
            6.0,
            (self.size.1 - 38.0).max(layout.viewport.bottom()),
            self.size.0 - 12.0,
            34.0,
        );
        ctx.fill_rounded_rect(footer, footer.width, footer.height, 4.0, colors.component);
        let title = self
            .content
            .borrow()
            .toolbar
            .hovered_key()
            .and_then(|key| self.items.iter().find(|item| item.action_id == key))
            .map(|item| item.label.clone())
            .unwrap_or_else(|| t("workspace.tools_hint"));
        text(
            ctx,
            &title,
            Rect::new(footer.x + 8.0, footer.y, footer.width - 16.0, footer.height),
            11.0,
            colors.text_secondary,
        );
        ctx.pop_clip();
    }
}
