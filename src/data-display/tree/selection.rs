//! Tree 的确定性多选、范围选择与命中几何。

use std::collections::HashSet;
use std::sync::Arc;

use crate::core::{Point, PointerModifiers, Rect};

use super::Tree;

impl Tree {
    pub(super) fn apply_pointer_selection(&mut self, key: &str, modifiers: PointerModifiers) {
        if !self.config.multiple {
            self.replace_selection(key);
            return;
        }

        let additive = modifiers.ctrl || modifiers.meta;
        if modifiers.shift
            && let Some(anchor) = self.primary_selected_key.clone()
            && let (Some(anchor_index), Some(target_index)) =
                (self.visible_row_index(&anchor), self.visible_row_index(key))
        {
            if !additive {
                Arc::make_mut(&mut self.selected_keys).clear();
            }
            let start = anchor_index.min(target_index);
            let end = anchor_index.max(target_index).saturating_add(1);
            let range = self
                .visible_range(start, end)
                .into_iter()
                .filter(|row| row.selectable)
                .map(|row| row.key)
                .collect::<Vec<_>>();
            Arc::make_mut(&mut self.selected_keys).extend(range);
            self.primary_selected_key = Some(key.to_string());
            return;
        }

        if additive {
            if self.selected_keys.contains(key) && self.selected_keys.len() == 1 {
                self.primary_selected_key = Some(key.to_string());
            } else if !Arc::make_mut(&mut self.selected_keys).remove(key) {
                Arc::make_mut(&mut self.selected_keys).insert(key.to_string());
                self.primary_selected_key = Some(key.to_string());
            } else if self.primary_selected_key.as_deref() == Some(key) {
                self.primary_selected_key = self.selected_keys_in_tree_order().last().cloned();
            }
            return;
        }
        self.replace_selection(key);
    }

    fn replace_selection(&mut self, key: &str) {
        let selected = Arc::make_mut(&mut self.selected_keys);
        selected.clear();
        selected.insert(key.to_string());
        self.selected_order = Arc::from(vec![key.to_string()]);
        self.primary_selected_key = Some(key.to_string());
    }

    pub(super) fn selected_keys_in_tree_order(&self) -> Vec<String> {
        let mut selected = Vec::with_capacity(self.selected_keys.len());
        let mut emitted = HashSet::with_capacity(self.selected_keys.len());
        for row in self.model.rows() {
            if self.selected_keys.contains(&row.key) {
                emitted.insert(row.key.clone());
                selected.push(row.key.clone());
            }
        }
        for key in self.selected_order.iter() {
            if self.selected_keys.contains(key) && emitted.insert(key.clone()) {
                selected.push(key.clone());
            }
        }
        selected
    }

    /// 返回世界坐标点命中的可见节点。
    pub fn key_at_point(&self, point: Point) -> Option<String> {
        let inverse = self.transform.world_transform.inverse()?;
        let (x, y) = inverse.transform_point(point.x, point.y);
        self.row_at(Point::new(x, y)).map(|row| row.key)
    }

    /// 返回可见节点在世界坐标中的行矩形；滚出视口的节点返回空。
    pub fn row_rect_for_key(&self, key: &str) -> Option<Rect> {
        let row_index = self.visible_row_index(key)?;
        let first = self.effective_scroll_row();
        let capacity = self.viewport_row_capacity();
        if row_index < first || row_index >= first.saturating_add(capacity) {
            return None;
        }
        let local_y = row_index.saturating_sub(first) as f32 * self.config.row_height;
        let (left, top) = self.transform.world_transform.transform_point(0.0, local_y);
        let (right, bottom) = self
            .transform
            .world_transform
            .transform_point(self.size.0, local_y + self.config.row_height);
        Some(Rect::new(
            left.min(right),
            top.min(bottom),
            (right - left).abs(),
            (bottom - top).abs(),
        ))
    }
}
