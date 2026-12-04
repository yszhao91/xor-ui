//! Table 行窗口、表头与分页几何。
use super::*;
impl Table {
    pub(super) fn header_height(&self) -> f32 {
        match self.config.size {
            Size::Small => 32.0,
            Size::Middle => 40.0,
            Size::Large => 48.0,
        }
    }

    pub(super) fn row_height(&self) -> f32 {
        match self.config.size {
            Size::Small => 34.0,
            Size::Middle => 42.0,
            Size::Large => 50.0,
        }
    }

    pub(super) fn expanded_height(&self) -> f32 {
        match self.config.size {
            Size::Small => 34.0,
            Size::Middle => 38.0,
            Size::Large => 44.0,
        }
    }

    pub(super) fn font_size(&self) -> f32 {
        match self.config.size {
            Size::Large => 14.0,
            Size::Small | Size::Middle => 13.0,
        }
    }

    pub(super) fn effective_columns(&self) -> Vec<TableColumn> {
        if self.config.columns.is_empty() {
            vec![TableColumn::new("value", "Value")]
        } else {
            self.config.columns.clone()
        }
    }

    pub(super) fn visible_range(&self) -> std::ops::Range<usize> {
        let Some(pagination) = &self.pagination else {
            return 0..self.rows.len();
        };
        let page_size = pagination.page_size.max(1);
        let current = pagination.current.max(1);
        let start = ((current - 1) * page_size).min(self.rows.len());
        let end = (start + page_size).min(self.rows.len());
        start..end
    }

    pub(super) fn visible_rows(&self) -> Vec<(usize, &TableRow)> {
        self.visible_range()
            .filter_map(|index| self.rows.get(index).map(|row| (index, row)))
            .collect()
    }

    pub(super) fn row_count_for_height(&self) -> usize {
        if self.rows.is_empty() {
            return 0;
        }
        self.visible_range().len()
    }

    pub(super) fn content_height(&self) -> f32 {
        if self.rows.is_empty() {
            return EMPTY_HEIGHT;
        }

        let mut height = self.row_count_for_height() as f32 * self.row_height();
        for (_, row) in self.visible_rows() {
            if self.is_expanded(row) && row.expand_content.is_some() {
                height += self.expanded_height();
            }
        }
        height
    }

    pub(super) fn footer_height(&self) -> f32 {
        if self.pagination.is_some() {
            PAGINATION_HEIGHT
        } else {
            0.0
        }
    }

    pub(super) fn natural_height(&self) -> f32 {
        self.header_height() + self.content_height() + self.footer_height()
    }

    pub(super) fn column_widths(&self) -> Vec<f32> {
        let columns = self.effective_columns();
        let fixed: f32 = columns.iter().filter_map(|column| column.width).sum();
        let flexible_count = columns
            .iter()
            .filter(|column| column.width.is_none())
            .count();
        let remaining = (self.body_width() - fixed).max(0.0);
        let flexible_width = if flexible_count > 0 {
            remaining / flexible_count as f32
        } else {
            0.0
        };

        columns
            .iter()
            .map(|column| column.width.unwrap_or(flexible_width).max(48.0))
            .collect()
    }

    pub(super) fn header_rect(&self) -> Rect {
        Rect::new(0.0, 0.0, self.width, self.header_height())
    }

    pub(super) fn body_rect(&self) -> Rect {
        Rect::new(0.0, self.header_height(), self.width, self.body_height())
    }

    pub(super) fn footer_rect(&self) -> Rect {
        Rect::new(
            0.0,
            self.header_height() + self.body_height(),
            self.width,
            self.footer_height(),
        )
    }

    pub(super) fn column_rects(&self, y: f32, height: f32) -> Vec<(String, Rect)> {
        let columns = self.effective_columns();
        let widths = self.column_widths();
        let mut x = 0.0;
        columns
            .into_iter()
            .zip(widths)
            .map(|(column, width)| {
                let rect = Rect::new(x, y, width, height);
                x += width;
                (column.key, rect)
            })
            .collect()
    }

    pub(super) fn row_layouts(&self) -> Vec<RowLayout> {
        let mut y = self.header_height() - self.scroll_offset;
        let mut layouts = Vec::new();
        for (row_index, row) in self.visible_rows() {
            let row_rect = Rect::new(0.0, y, self.width, self.row_height());
            y += self.row_height();
            let expanded_rect = if self.is_expanded(row) && row.expand_content.is_some() {
                let rect = Rect::new(0.0, y, self.width, self.expanded_height());
                y += self.expanded_height();
                Some(rect)
            } else {
                None
            };
            layouts.push(RowLayout {
                row_index,
                row_rect,
                expanded_rect,
            });
        }
        layouts
    }

    pub(super) fn page_count(&self) -> usize {
        let Some(pagination) = &self.pagination else {
            return 1;
        };
        let page_size = pagination.page_size.max(1);
        pagination
            .total
            .max(self.rows.len())
            .max(1)
            .div_ceil(page_size)
    }

    pub(super) fn prev_rect(&self) -> Rect {
        let footer = self.footer_rect();
        Rect::new(
            footer.right() - PAGER_BUTTON_SIZE * 2.0 - 56.0,
            footer.y + (footer.height - PAGER_BUTTON_SIZE) / 2.0,
            PAGER_BUTTON_SIZE,
            PAGER_BUTTON_SIZE,
        )
    }

    pub(super) fn next_rect(&self) -> Rect {
        let prev = self.prev_rect();
        Rect::new(
            prev.right() + 44.0,
            prev.y,
            PAGER_BUTTON_SIZE,
            PAGER_BUTTON_SIZE,
        )
    }

    pub(super) fn event_point(&self, event: &UiEvent) -> Option<Point> {
        self.transform.event_point_to_local(event)
    }

    pub(super) fn row_at(&self, point: Point) -> Option<usize> {
        if !self.body_rect().contains(point) {
            return None;
        }
        self.row_layouts()
            .into_iter()
            .find(|layout| layout.row_rect.contains(point))
            .map(|layout| layout.row_index)
    }

    pub(super) fn column_at(&self, point: Point) -> Option<String> {
        if !self.header_rect().contains(point) {
            return None;
        }
        self.column_rects(0.0, self.header_height())
            .into_iter()
            .find(|(_, rect)| rect.contains(point))
            .map(|(key, _)| key)
    }

    pub(super) fn expand_rect_for_row(&self, row_rect: Rect) -> Rect {
        Rect::new(
            row_rect.x + CELL_PADDING_X - 2.0,
            row_rect.y + (row_rect.height - EXPAND_ICON_SIZE) / 2.0,
            EXPAND_ICON_SIZE,
            EXPAND_ICON_SIZE,
        )
    }

    pub(super) fn expandable_row_at(&self, point: Point) -> Option<usize> {
        if !self.body_rect().contains(point) {
            return None;
        }
        self.row_layouts().into_iter().find_map(|layout| {
            let row = self.rows.get(layout.row_index)?;
            if row.expand_content.is_some()
                && self.expand_rect_for_row(layout.row_rect).contains(point)
            {
                Some(layout.row_index)
            } else {
                None
            }
        })
    }
}
