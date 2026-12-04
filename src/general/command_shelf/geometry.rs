//! 搜索/分类固定在头部，正文所有组/按钮矩形来自唯一原Toolbar。
use super::*;
const GAP: f32 = 4.0;
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Hit {
    Category(Option<String>),
    Group(String),
    Command(String),
}
pub(super) struct ShelfLayout {
    pub categories: Vec<(Option<String>, Rect)>,
    pub groups: Vec<(String, usize, Rect)>,
    pub items: Vec<(usize, Rect)>,
    pub viewport: Rect,
    pub content_height: f32,
}
impl CommandShelf {
    pub(super) fn search_rect(&self) -> Rect {
        Rect::new(10.0, 44.0, (self.size.0 - 20.0).max(0.0), 26.0)
    }
    pub(super) fn category_layout(&self) -> (Vec<(Option<String>, Rect)>, f32) {
        let mut names = vec![None];
        names.extend(self.categories().into_iter().map(Some));
        let columns = ((self.size.0 - 20.0) / 104.0).floor().clamp(1.0, 3.0) as usize;
        let width = ((self.size.0 - 20.0) - GAP * (columns - 1) as f32).max(0.0) / columns as f32;
        let rows = names.len().div_ceil(columns);
        (
            names
                .into_iter()
                .enumerate()
                .map(|(i, name)| {
                    (
                        name,
                        Rect::new(
                            10.0 + (i % columns) as f32 * (width + GAP),
                            76.0 + (i / columns) as f32 * 24.0,
                            width,
                            22.0,
                        ),
                    )
                })
                .collect(),
            76.0 + rows as f32 * 24.0 + 6.0,
        )
    }
    pub(super) fn body_viewport(&self) -> Rect {
        let (_, top) = self.category_layout();
        Rect::new(
            6.0,
            top,
            (self.size.0 - 12.0).max(0.0),
            (self.size.1 - top - 42.0).max(0.0),
        )
    }
    pub(super) fn shelf_layout(&self) -> ShelfLayout {
        self.refresh_content();
        let viewport = self.body_viewport();
        let content = self.content.borrow();
        let rects = content.toolbar.layout_items();
        let local = |rect: Rect| Rect::new(rect.x + viewport.x, rect.y, rect.width, rect.height);
        let groups = content
            .groups
            .iter()
            .filter_map(|group| {
                Some((
                    group.id.clone(),
                    group.count,
                    local(rects.get(group.header)?.1),
                ))
            })
            .collect();
        let items = rects
            .into_iter()
            .filter_map(|(index, rect)| Some((content.sources[index]?, local(rect))))
            .collect();
        ShelfLayout {
            categories: self.category_layout().0,
            groups,
            items,
            viewport,
            content_height: content.toolbar.content_height(),
        }
    }
    pub(super) fn displayed_rect(&self, rect: Rect, layout: &ShelfLayout) -> Rect {
        Rect::new(
            rect.x,
            layout.viewport.y + rect.y - self.offset,
            rect.width,
            rect.height,
        )
    }
    pub(super) fn hit_at(&self, point: Point, layout: &ShelfLayout) -> Option<Hit> {
        for (category, rect) in &layout.categories {
            if rect.contains(point) {
                return Some(Hit::Category(category.clone()));
            }
        }
        if layout.viewport.width <= 0.0
            || layout.viewport.height <= 0.0
            || !layout.viewport.contains(point)
            || point.x >= layout.viewport.right() - 10.0
        {
            return None;
        }
        for (group, _, rect) in &layout.groups {
            if rect.width > 0.0
                && rect.height > 0.0
                && self.displayed_rect(*rect, layout).contains(point)
            {
                return Some(Hit::Group(group.clone()));
            }
        }
        layout.items.iter().find_map(|(index, rect)| {
            let item = &self.items[*index];
            (!item.disabled
                && rect.width > 0.0
                && rect.height > 0.0
                && self.displayed_rect(*rect, layout).contains(point))
            .then(|| Hit::Command(item.action_id.clone()))
        })
    }
}
