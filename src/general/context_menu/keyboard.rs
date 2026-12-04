//! 方向键使用实际级联深度，跳过分隔项与禁用项并保持选中行可见。
use super::*;
impl ContextMenu {
    pub(super) fn move_keyboard_selection(&mut self, direction: i32, edge: Option<bool>) {
        let depth = self.focused_depth;
        let Some(items) = self.items_at_depth(depth) else {
            return;
        };
        let indices = items
            .iter()
            .enumerate()
            .filter(|(_, item)| !item.disabled && !item.separator)
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        if indices.is_empty() {
            return;
        }
        let current = indices
            .iter()
            .position(|index| self.selection_path.get(depth) == Some(&items[*index].key));
        let target = match edge {
            Some(false) => 0,
            Some(true) => indices.len() - 1,
            None => current
                .map(|index| (index as i32 + direction).rem_euclid(indices.len() as i32) as usize)
                .unwrap_or(if direction < 0 { indices.len() - 1 } else { 0 }),
        };
        self.select_item(depth, indices[target]);
        self.expanded_depth = depth;
        self.ensure_keyboard_visible();
    }
    pub(super) fn enter_keyboard_submenu(&mut self) {
        let depth = self.focused_depth;
        if self.selection_path.get(depth).is_none() {
            self.move_keyboard_selection(1, Some(false));
        }
        let branch = self
            .items_at_depth(depth)
            .and_then(|items| {
                items
                    .iter()
                    .find(|item| self.selection_path.get(depth) == Some(&item.key))
            })
            .is_some_and(|item| !item.children.is_empty() && !item.disabled);
        if branch {
            self.focused_depth += 1;
            self.move_keyboard_selection(1, Some(false));
        }
    }
    pub(super) fn leave_keyboard_submenu(&mut self) {
        if self.focused_depth > 0 {
            self.selection_path.truncate(self.focused_depth);
            self.focused_depth -= 1;
            self.expanded_depth = self.focused_depth;
        }
    }
    pub(super) fn activate_keyboard_selection(&mut self, ctx: &mut EventCtx) -> EventPropagation {
        let depth = self.focused_depth;
        if self.selection_path.get(depth).is_none() {
            self.move_keyboard_selection(1, Some(false));
        }
        let index = self.items_at_depth(depth).and_then(|items| {
            items
                .iter()
                .position(|item| self.selection_path.get(depth) == Some(&item.key))
        });
        let Some(index) = index else {
            return EventPropagation::Stop;
        };
        if self
            .items_at_depth(depth)
            .is_some_and(|items| !items[index].children.is_empty())
        {
            self.enter_keyboard_submenu();
            EventPropagation::Stop
        } else {
            self.activate_item(ctx, depth, index)
        }
    }
}
