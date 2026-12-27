//! 只查展开索引和已有行，不为键盘导航物化整棵树。
use super::super::collection_navigation as navigation;
use super::Tree;
use crate::KeyCode;
impl Tree {
    pub(super) fn navigate(&mut self, key: KeyCode) -> bool {
        if !self.config.selectable {
            return false;
        }
        let current = self.selected_key().and_then(|key| self.view.row_index(key));
        let row_at = |i| {
            self.view
                .model_index(i)
                .and_then(|index| self.model.row(index))
        };
        if let Some(row) = current.and_then(row_at) {
            let id = row.key.clone();
            match key {
                KeyCode::Left | KeyCode::Right
                    if row.has_children && self.is_expanded(&id) == (key == KeyCode::Left) =>
                {
                    self.toggle_expand(&id);
                    return true;
                }
                KeyCode::Space if self.config.checkable && row.checkable => {
                    self.toggle_checked(&id);
                    return true;
                }
                _ => {}
            }
        }
        let Some(row) = navigation::destination(key, 0..self.view.len(), current, |i| {
            row_at(i).is_some_and(|row| row.selectable)
        })
        .and_then(row_at) else {
            return false;
        };
        let id = row.key.clone();
        self.apply_pointer_selection(&id, Default::default());
        self.reveal_key(&id);
        true
    }
}
