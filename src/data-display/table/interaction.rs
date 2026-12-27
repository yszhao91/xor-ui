//! Table 原选择、排序与分页行为。
use super::*;
impl Table {
    pub(super) fn is_selected(&self, row: &TableRow) -> bool {
        self.selection
            .selected_keys
            .iter()
            .any(|key| key == &row.key)
    }

    pub(super) fn is_expanded(&self, row: &TableRow) -> bool {
        self.expandable
            .expanded_keys
            .iter()
            .any(|key| key == &row.key)
    }

    pub(super) fn toggle_selection(&mut self, row_index: usize) {
        let Some(row) = self.rows.get(row_index) else {
            return;
        };
        if row.disabled {
            return;
        }

        self.clicked_row_key = Some(row.key.clone());
        if let Some(position) = self
            .selection
            .selected_keys
            .iter()
            .position(|key| key == &row.key)
        {
            self.selection.selected_keys.remove(position);
        } else {
            self.selection.selected_keys.push(row.key.clone());
        }
    }

    pub(super) fn toggle_expanded(&mut self, row_index: usize) {
        let Some(row) = self.rows.get(row_index) else {
            return;
        };
        if row.expand_content.is_none() {
            return;
        }

        if let Some(position) = self
            .expandable
            .expanded_keys
            .iter()
            .position(|key| key == &row.key)
        {
            self.expandable.expanded_keys.remove(position);
        } else {
            self.expandable.expanded_keys.push(row.key.clone());
        }
    }

    pub(super) fn cycle_sort(&mut self, column_key: String) {
        self.clicked_column_key = Some(column_key.clone());
        self.sorter = match self.sorter.take() {
            Some(sorter)
                if sorter.column_key == column_key && sorter.order == TableSortOrder::Ascend =>
            {
                Some(TableSorter {
                    column_key,
                    order: TableSortOrder::Descend,
                })
            }
            Some(sorter)
                if sorter.column_key == column_key && sorter.order == TableSortOrder::Descend =>
            {
                None
            }
            _ => Some(TableSorter {
                column_key,
                order: TableSortOrder::Ascend,
            }),
        };
    }

    pub(super) fn move_hover(&mut self, key: KeyCode) -> EventPropagation {
        use super::super::collection_navigation as navigation;
        let range = self.visible_range();
        let current = self
            .hovered_row_key
            .as_ref()
            .and_then(|key| range.clone().find(|i| self.rows[*i].key == *key));
        let Some(next) =
            navigation::destination(key, range.clone(), current, |i| !self.rows[i].disabled)
        else {
            return EventPropagation::Continue;
        };
        self.hovered_row_key = Some(self.rows[next].key.clone());
        let top = self.rows_height(range.start..next);
        self.scroll_offset = navigation::reveal(
            self.scroll_offset,
            top,
            self.row_height(),
            self.body_height(),
        );
        EventPropagation::Stop
    }

    pub(super) fn handle_pagination_click(&mut self, point: Point) -> bool {
        let page_count = self.page_count();
        let prev_rect = self.prev_rect();
        let next_rect = self.next_rect();
        let Some(pagination) = &mut self.pagination else {
            return false;
        };

        if prev_rect.contains(point) {
            pagination.current = pagination.current.saturating_sub(1).max(1);
            self.hovered_row_key = None;
            self.scroll_offset = 0.;
            return true;
        }
        if next_rect.contains(point) {
            pagination.current = pagination.current.saturating_add(1).min(page_count);
            self.hovered_row_key = None;
            self.scroll_offset = 0.;
            return true;
        }
        false
    }
}
