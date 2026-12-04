//! 菜单行度量与窗口约束；绘制和命中共享这些矩形。
use super::*;
impl ContextMenu {
    pub(super) fn row_height(&self, item: &ContextMenuItem) -> f32 {
        if item.separator {
            9.0
        } else {
            self.config.item_height.max(16.0)
        }
    }
    pub(super) fn menu_height_for(&self, items: &[ContextMenuItem]) -> f32 {
        items.iter().map(|item| self.row_height(item)).sum::<f32>() + 8.0
    }
    pub(super) fn viewport_rect(&self) -> Option<Rect> {
        self.viewport.or_else(|| {
            (self.size.0 > 1.0 && self.size.1 > 1.0).then_some(Rect::new(
                0.0,
                0.0,
                self.size.0,
                self.size.1,
            ))
        })
    }
    pub(super) fn menu_width_for(&self, items: &[ContextMenuItem], minimum: f32) -> f32 {
        let width = items
            .iter()
            .filter(|item| !item.separator)
            .map(|item| {
                measure_menu_text(&item.label, 13.0)
                    + item
                        .shortcut
                        .as_ref()
                        .map_or(0.0, |key| measure_menu_text(key, 12.0) + 12.0)
                    + 64.0
            })
            .fold(minimum.max(1.0), f32::max)
            .min(420.0);
        self.viewport_rect()
            .map_or(width, |view| width.min((view.width - 8.0).max(1.0)))
    }
    pub(super) fn panel_rect(&self, items: &[ContextMenuItem], anchor: Rect, child: bool) -> Rect {
        let width = self.menu_width_for(
            items,
            if child {
                self.config.submenu_width
            } else {
                self.config.menu_width
            },
        );
        let natural = self.menu_height_for(items);
        let height = self
            .viewport_rect()
            .map_or(natural, |view| natural.min((view.height - 8.0).max(1.0)));
        let mut x = if child { anchor.right() } else { anchor.x };
        let mut y = if child {
            anchor.y - MENU_PADDING
        } else {
            anchor.y
        };
        if let Some(view) = self.viewport_rect() {
            if child && x + width > view.right() - 4.0 {
                x = anchor.x - width;
            }
            x = x.clamp(view.x + 4.0, (view.right() - width - 4.0).max(view.x + 4.0));
            y = y.clamp(
                view.y + 4.0,
                (view.bottom() - height - 4.0).max(view.y + 4.0),
            );
        }
        Rect::new(x, y, width, height)
    }
    pub(super) fn visible_rects(
        &self,
        menu: Rect,
        items: &[ContextMenuItem],
        offset: f32,
    ) -> Vec<(usize, Rect)> {
        let mut y = menu.y + MENU_PADDING - offset;
        items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let height = self.row_height(item);
                let rect = Rect::new(menu.x, y, menu.width, height);
                y += height;
                (rect.y >= menu.y + MENU_PADDING - 0.01
                    && rect.bottom() <= menu.bottom() - MENU_PADDING + 0.01)
                    .then_some((index, rect))
            })
            .collect()
    }
    pub(super) fn inside_menu_area(&self, point: Point) -> bool {
        self.open && self.panels().iter().any(|panel| panel.rect.contains(point))
    }
    pub(super) fn overlay_bounds(&self) -> Rect {
        let panels = self.panels();
        let bounds = panels
            .iter()
            .map(|panel| panel.rect)
            .reduce(union_rect)
            .unwrap_or(Rect::new(self.anchor.x, self.anchor.y, 1.0, 1.0));
        let bounds = self
            .trigger_region
            .map_or(bounds, |trigger| union_rect(bounds, trigger));
        self.transform.local_rect_to_world(bounds)
    }
}
