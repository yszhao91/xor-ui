//! 双层工具带的几何与呈现；命中、焦点及命令仍由原 Toolbar 持有。
use super::*;
use crate::core::{TextAlign, TextBaseline};

const CONTEXT_HEIGHT: f32 = 28.0;

pub(super) fn render_context_band(ctx: &mut UIRenderContext, size: (f32, f32)) {
    let height = CONTEXT_HEIGHT.min(size.1 * 0.4);
    let mut band = crate::general::StyledSurface::from_rect(Rect::new(0.0, 0.0, size.0, height))
        .style(StyleProps::new().background(ctx.theme.colors.bg_container));
    Component::render(&mut band, ctx);
    let mut border =
        crate::general::StyledSurface::from_rect(Rect::new(0.0, height - 1.0, size.0, 1.0))
            .style(StyleProps::new().background(ctx.theme.colors.border_secondary));
    Component::render(&mut border, ctx);
}

impl Toolbar {
    pub(super) fn ribbon_item_rects(
        &self,
        styles: &[super::groups::ToolbarGroupStyle],
    ) -> Vec<(usize, Rect)> {
        let Some(spans) = super::group_span::layout(&self.items, &self.config, self.size.0) else {
            // 无效测量没有可绘制或可命中的槽，不能交给分隔线重建伪几何。
            return vec![Rect::new(0.0, 0.0, 0.0, 0.0); self.items.len()]
                .into_iter()
                .enumerate()
                .collect();
        };
        let context_height = CONTEXT_HEIGHT.min(self.size.1 * 0.4);
        spans
            .into_iter()
            .enumerate()
            .map(|(index, (x, width))| {
                let item = &self.items[index];
                let context = item.placement.is_context();
                let y = if context { 2.0 } else { context_height + 3.0 };
                let mut height = if context {
                    context_height - 4.0
                } else {
                    (self.size.1 - context_height - 18.0).max(1.0)
                };
                if !context && styles[index] == super::groups::ToolbarGroupStyle::IconsOnly {
                    height = height.min(28.0);
                }
                let rect = if item.kind == ToolbarItemKind::GroupLabel {
                    Rect::new(x, self.size.1 - 14.0, width, 12.0)
                } else {
                    Self::make_item_rect(item, x, y, width, height)
                };
                (index, rect)
            })
            .collect()
    }
}

pub(super) fn render_tool(
    ctx: &mut UIRenderContext,
    item: &ToolbarItem,
    rect: Rect,
    color: [f32; 4],
    icon_size: f32,
) {
    ctx.push_clip(rect);
    let size = icon_size
        .max(24.0)
        .clamp(12.0, (rect.height - 22.0).max(12.0));
    if let Some(icon) = item.icon_key() {
        let _ = ctx.draw_icon_key(
            icon,
            Point::new(rect.x + (rect.width - size) / 2.0, rect.y + 3.0),
            size,
            color,
        );
    }
    let label =
        crate::core::text_fit::fit_text(ctx, &item.label, (rect.width - 8.0).max(0.0), 12.0);
    ctx.draw_text(
        &label,
        Point::new(rect.x + rect.width / 2.0, rect.bottom() - 8.0),
        TextAlign::Center,
        TextBaseline::Middle,
        color,
        12.0,
    );
    ctx.pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{EventCtx, Transform2D};

    #[test]
    fn ribbon_context_and_tools_have_distinct_hit_rows_and_preserve_end_actions() {
        let mut toolbar = Toolbar::with_config(
            vec![
                ToolbarItem::toggle("mode", "草图", 84.0)
                    .active(true)
                    .placement(ToolbarItemPlacement::ContextStart),
                ToolbarItem::button("finish", "完成", 80.0)
                    .placement(ToolbarItemPlacement::ContextEnd),
                ToolbarItem::group_label("绘制", 34.0),
                ToolbarItem::button("line", "线段", 66.0).icon(SemanticIcon::Line),
                ToolbarItem::button("circle", "圆", 66.0).icon(SemanticIcon::Circle),
                ToolbarItem::button("more", "更多", 66.0).placement(ToolbarItemPlacement::End),
            ],
            ToolbarConfig {
                appearance: ToolbarAppearance::Ribbon,
                height: 84.0,
                ..Default::default()
            },
        );
        toolbar.update_transform(&Transform2D::identity());
        let mode = toolbar.item_rect("mode").unwrap();
        let line = toolbar.item_rect("line").unwrap();
        assert!(mode.bottom() < line.y);
        assert!(toolbar.item_rect("finish").unwrap().right() <= toolbar.size.0);
        assert!(
            toolbar.item_rect("more").unwrap().x >= toolbar.item_rect("circle").unwrap().right()
        );
        for (key, rect) in [("mode", mode), ("line", line)] {
            toolbar.handle_event(
                &mut EventCtx::default(),
                &UiEvent::pointer_click(Point::new(rect.x + 5.0, rect.y + 5.0)),
            );
            assert_eq!(toolbar.take_clicked_key().as_deref(), Some(key));
        }
    }
}
