//! 工具族标题与按钮共享同一布局结果，不持有第二份交互或执行状态。
use super::*;

impl Toolbar {
    pub(super) fn grouped_item_rects(&self, styles: &[ToolbarGroupStyle]) -> Vec<(usize, Rect)> {
        let Some(spans) = super::group_span::layout(&self.items, &self.config, self.size.0) else {
            // 无效测量没有可绘制或可命中的槽，不能交给分隔线重建伪几何。
            return vec![Rect::new(0.0, 0.0, 0.0, 0.0); self.items.len()]
                .into_iter()
                .enumerate()
                .collect();
        };
        spans
            .into_iter()
            .enumerate()
            .map(|(index, (x, width))| {
                let item = &self.items[index];
                let rect = match item.kind {
                    ToolbarItemKind::GroupLabel => Rect::new(x, self.size.1 - 14.0, width, 12.0),
                    ToolbarItemKind::Separator => {
                        Rect::new(x, 5.0, width, (self.size.1 - 10.0).max(1.0))
                    }
                    _ => {
                        let height = (self.size.1 - 18.0).max(1.0);
                        Rect::new(
                            x,
                            3.0,
                            width,
                            if styles[index] == ToolbarGroupStyle::IconsOnly {
                                height.min(28.0)
                            } else {
                                height
                            },
                        )
                    }
                };
                (index, rect)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{EventCtx, Transform2D};

    #[test]
    fn group_caption_uses_family_span_and_never_acts_as_a_command() {
        let mut toolbar = Toolbar::with_config(
            vec![
                ToolbarItem::group_label("绘制", 34.0),
                ToolbarItem::button("line", "线段", 64.0),
                ToolbarItem::button("circle", "圆", 54.0),
                ToolbarItem::separator(),
                ToolbarItem::group_label("修改", 34.0),
                ToolbarItem::button("trim", "裁剪", 64.0),
            ],
            ToolbarConfig {
                appearance: ToolbarAppearance::Grouped,
                ..Default::default()
            },
        );
        toolbar.update_transform(&Transform2D::identity());
        let rows = toolbar.item_rects();
        assert_eq!(rows[0].1.x, rows[1].1.x);
        assert_eq!(rows[0].1.right(), rows[2].1.right());
        assert!(rows[0].1.y >= rows[1].1.bottom());
        assert!(rows[5].1.right() <= toolbar.size.0 - toolbar.config.padding_x);
        let caption = rows[0].1;
        let mut ctx = EventCtx::default();
        toolbar.handle_event(
            &mut ctx,
            &UiEvent::pointer_click(Point::new(caption.x + 4.0, caption.y + 4.0)),
        );
        assert!(toolbar.take_clicked_key().is_none());
        let button = rows[1].1;
        toolbar.handle_event(
            &mut ctx,
            &UiEvent::pointer_click(Point::new(button.x + 4.0, button.y + 4.0)),
        );
        assert_eq!(toolbar.take_clicked_key().as_deref(), Some("line"));
    }
}
