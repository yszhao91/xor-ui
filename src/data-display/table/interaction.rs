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

    pub(super) fn move_hover(&mut self, delta: isize) -> EventPropagation {
        if self.rows.is_empty() {
            return EventPropagation::Continue;
        }
        let visible: Vec<usize> = self.visible_range().collect();
        if visible.is_empty() {
            return EventPropagation::Continue;
        }

        let current = self
            .hovered_row_key
            .as_ref()
            .and_then(|key| self.rows.iter().position(|row| &row.key == key))
            .and_then(|row_index| visible.iter().position(|index| *index == row_index));

        let next_position = match current {
            Some(current) => {
                let raw = current as isize + delta;
                raw.clamp(0, visible.len() as isize - 1) as usize
            }
            None => 0,
        };

        if let Some(row) = self.rows.get(visible[next_position]) {
            self.hovered_row_key = Some(row.key.clone());
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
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
            return true;
        }
        if next_rect.contains(point) {
            pagination.current = (pagination.current + 1).min(page_count);
            self.hovered_row_key = None;
            return true;
        }
        false
    }
}
