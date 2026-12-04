//! 侧边工具布局复用 Toolbar 条目和输入所有者，不复制命令或选择状态。
use super::*;

impl Toolbar {
    pub(super) fn vertical_item_rects(&self) -> Vec<(usize, Rect)> {
        let mut rects = vec![Rect::new(0.0, 0.0, 0.0, 0.0); self.items.len()];
        self.visit_vertical_item_rects(|index, rect| rects[index] = rect);
        rects.into_iter().enumerate().collect()
    }

    /// 原竖向几何的唯一循环；命中可借用逐项结果，无需临时矩形表。
    /// 回调沿原 End 逆序再 Start 顺序，公开集合仍保持原索引顺序。
    pub(super) fn visit_vertical_item_rects(&self, mut visit: impl FnMut(usize, Rect)) {
        let mut top = self.config.padding_x;
        let mut bottom = self.size.1 - self.config.padding_x;
        let width = (self.size.0 - self.config.padding_x * 2.0).max(0.0);
        for end in [true, false] {
            for offset in 0..self.items.len() {
                let index = if end {
                    self.items.len() - 1 - offset
                } else {
                    offset
                };
                let item = &self.items[index];
                if item.placement.is_end() != end {
                    continue;
                }
                let height = if item.kind == ToolbarItemKind::Separator {
                    1.0
                } else {
                    self.config.button_height
                };
                let y = if end {
                    bottom -= height;
                    bottom
                } else {
                    top
                };
                // 隐藏越界条目必须同时失去命中资格，不能在下面的面板上留下幽灵按钮。
                let limit = if end {
                    self.size.1 - self.config.padding_x
                } else {
                    bottom + self.config.gap
                };
                let rect = if y >= self.config.padding_x && y + height <= limit {
                    Rect::new(self.config.padding_x, y, width, height)
                } else {
                    Rect::new(0.0, 0.0, 0.0, 0.0)
                };
                visit(index, rect);
                if end {
                    bottom -= self.config.gap;
                } else {
                    top += height + self.config.gap;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{EventCtx, Transform2D};

    #[test]
    fn vertical_actions_use_their_real_bounds_and_disabled_actions_do_not_fire() {
        let mut toolbar = Toolbar::with_config(
            vec![
                ToolbarItem::icon_button("move", SemanticIcon::Move3D, 32.0),
                ToolbarItem::icon_button("locked", SemanticIcon::Scale, 32.0).disabled(true),
                ToolbarItem::icon_button("tail", SemanticIcon::Assistant, 32.0)
                    .placement(ToolbarItemPlacement::End),
            ],
            ToolbarConfig {
                appearance: ToolbarAppearance::Vertical,
                height: 240.0,
                padding_x: 6.0,
                gap: 4.0,
                button_height: 32.0,
                ..Default::default()
            },
        );
        toolbar.update_transform(&Transform2D::identity());
        let first = toolbar.item_rect("move").unwrap();
        let second = toolbar.item_rect("locked").unwrap();
        assert!(first.bottom() < second.y);
        assert!(toolbar.item_rect("tail").unwrap().y > second.bottom());
        for (key, expected) in [("move", Some("move")), ("locked", None)] {
            let rect = toolbar.item_rect(key).unwrap();
            toolbar.handle_event(
                &mut EventCtx::default(),
                &UiEvent::pointer_click(Point::new(rect.x + 4.0, rect.y + 4.0)),
            );
            assert_eq!(toolbar.take_clicked_key().as_deref(), expected);
        }
    }
}
