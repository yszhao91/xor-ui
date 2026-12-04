//! 单按钮正文沿原工具栏主题状态绘制；纯图标不会清空原名称。
use super::*;
use crate::core::{TextAlign, TextBaseline};
use crate::general::StyledIcon;
impl Toolbar {
    pub(super) fn render_item_content(
        &self,
        ctx: &mut UIRenderContext,
        item: &ToolbarItem,
        rect: Rect,
        text: [f32; 4],
    ) {
        let icon_size = self
            .config
            .icon_size
            .min((rect.height - 4.0).max(0.0))
            .max(0.0);
        let center_y = rect.y + rect.height / 2.0;
        let has_label = !item.label.is_empty();
        // 长标题只能占本按钮的文字槽，保留完整工具提示作为发现入口。
        ctx.push_clip(rect);
        match (item.icon_key(), has_label) {
            (Some(icon), true) => {
                let gap = 6.0;
                let label_width = ctx.measure_text(&item.label, 12.0);
                let content_width = icon_size + gap + label_width;
                let content_x = rect.x + ((rect.width - content_width) / 2.0).max(6.0);
                let _ = ctx.draw_icon_key(
                    icon,
                    Point::new(content_x, center_y - icon_size / 2.0),
                    icon_size,
                    text,
                );
                let fitted = crate::core::text_fit::fit_text(
                    ctx,
                    &item.label,
                    (rect.right() - content_x - icon_size - gap - 6.0).max(0.0),
                    12.0,
                );
                ctx.draw_text(
                    &fitted,
                    Point::new(content_x + icon_size + gap, center_y),
                    TextAlign::Left,
                    TextBaseline::Middle,
                    text,
                    12.0,
                );
            }
            (Some(icon), false) => {
                let _ = ctx.draw_icon_key(
                    icon,
                    Point::new(
                        rect.x + rect.width / 2.0 - icon_size / 2.0,
                        center_y - icon_size / 2.0,
                    ),
                    icon_size,
                    text,
                );
            }
            (None, true) => {
                let fitted = crate::core::text_fit::fit_text(
                    ctx,
                    &item.label,
                    (rect.width - 8.0).max(0.0),
                    12.0,
                );
                ctx.draw_text(
                    &fitted,
                    Point::new(rect.x + rect.width / 2.0, center_y),
                    TextAlign::Center,
                    TextBaseline::Middle,
                    text,
                    12.0,
                );
            }
            (None, false) => {}
        }

        if item.kind == ToolbarItemKind::Dropdown {
            let mut dropdown_icon = StyledIcon::new(SemanticIcon::ChevronDown, 10.0)
                .position(rect.right() - 18.0, center_y - 5.0)
                .style(StyleProps::new().size(10.0, 10.0).color(text));
            Component::render(&mut dropdown_icon, ctx);
        }
        ctx.pop_clip();
    }
}
