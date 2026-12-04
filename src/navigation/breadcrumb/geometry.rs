//! geometry：复用原类型和状态，保留原执行顺序。
use super::*;

impl Breadcrumb {
    pub(super) fn text_width(text: &str) -> f32 {
        (text.chars().count() as f32 * 7.4).max(8.0)
    }

    pub(super) fn item_width(item: &BreadcrumbItem) -> f32 {
        let icon_width = if item.icon.is_some() {
            ICON_SIZE + ICON_GAP
        } else {
            0.0
        };
        ITEM_PADDING_X * 2.0 + icon_width + Self::text_width(&item.title)
    }

    pub(super) fn layouts(&self) -> Vec<BreadcrumbLayout> {
        let mut x = PADDING_X;
        let y = PADDING_Y;
        let mut layouts = Vec::with_capacity(self.items.len());

        for (index, item) in self.items.iter().enumerate() {
            let width = Self::item_width(item);
            let item_rect = Rect::new(x, y, width, ITEM_HEIGHT);
            let mut content_x = item_rect.x + ITEM_PADDING_X;
            let icon_rect = item.icon.map(|_| {
                let rect = Rect::new(
                    content_x,
                    item_rect.y + (ITEM_HEIGHT - ICON_SIZE) / 2.0,
                    ICON_SIZE,
                    ICON_SIZE,
                );
                content_x += ICON_SIZE + ICON_GAP;
                rect
            });
            let text_rect = Rect::new(
                content_x,
                item_rect.y,
                (item_rect.right() - ITEM_PADDING_X - content_x).max(1.0),
                ITEM_HEIGHT,
            );
            x = item_rect.right();

            let separator_rect = (index + 1 < self.items.len()).then(|| {
                let rect = Rect::new(x + ITEM_GAP, y, SEPARATOR_WIDTH, ITEM_HEIGHT);
                x = rect.right() + ITEM_GAP;
                rect
            });

            layouts.push(BreadcrumbLayout {
                index,
                item_rect,
                icon_rect,
                text_rect,
                separator_rect,
            });
        }

        layouts
    }

    pub(super) fn natural_width(&self) -> f32 {
        let layouts = self.layouts();
        let measured = layouts
            .last()
            .map(|layout| layout.separator_rect.unwrap_or(layout.item_rect).right() + PADDING_X)
            .unwrap_or(DEFAULT_WIDTH);
        measured.max(self.size.0)
    }

    pub(super) fn natural_height(&self) -> f32 {
        self.size.1.max(DEFAULT_HEIGHT)
    }

    pub(super) fn is_current(&self, index: usize) -> bool {
        self.current_index() == Some(index)
    }

    pub(super) fn can_activate(&self, index: usize) -> bool {
        if self.config.disabled {
            return false;
        }
        let Some(item) = self.items.get(index) else {
            return false;
        };
        !item.disabled && (!self.is_current(index) || item.href.is_some())
    }

    pub(super) fn item_at(&self, point: Point) -> Option<usize> {
        self.layouts()
            .into_iter()
            .find(|layout| layout.item_rect.contains(point))
            .map(|layout| layout.index)
    }
}
