//! 级联面板只借用原菜单树，选择路径和滚动位置由原组件唯一持有。
use super::*;
pub(super) struct ContextPanel<'a> {
    pub rect: Rect,
    pub items: &'a [ContextMenuItem],
    pub rows: Vec<(usize, Rect)>,
    pub max_scroll: f32,
    pub scroll: f32,
}
impl ContextMenu {
    pub(super) fn items_at_depth(&self, depth: usize) -> Option<&[ContextMenuItem]> {
        let mut items = self.items.as_slice();
        for key in self.selection_path.iter().take(depth) {
            items = &items.iter().find(|item| &item.key == key)?.children;
        }
        (self.selection_path.len() >= depth).then_some(items)
    }
    pub(super) fn panels(&self) -> Vec<ContextPanel<'_>> {
        let mut panels = Vec::new();
        let mut items = self.items.as_slice();
        let mut anchor = Rect::new(self.anchor.x, self.anchor.y, 0.0, 0.0);
        for depth in 0..=self.expanded_depth.min(self.selection_path.len()) {
            if items.is_empty() {
                break;
            }
            let rect = self.panel_rect(items, anchor, depth > 0);
            let max_scroll = (self.menu_height_for(items) - rect.height).max(0.0);
            let scroll = self
                .scroll_offsets
                .get(depth)
                .copied()
                .unwrap_or(0.0)
                .clamp(0.0, max_scroll);
            let rows = self.visible_rects(rect, items, scroll);
            let next = self.selection_path.get(depth).and_then(|key| {
                rows.iter().find_map(|(index, row)| {
                    let item = &items[*index];
                    (item.key == *key
                        && !item.disabled
                        && !item.separator
                        && !item.children.is_empty())
                    .then_some((
                        item.children.as_slice(),
                        Rect::new(rect.x, row.y, rect.width, row.height),
                    ))
                })
            });
            panels.push(ContextPanel {
                rect,
                items,
                rows,
                max_scroll,
                scroll,
            });
            let Some((children, row)) = next else {
                break;
            };
            items = children;
            anchor = row;
        }
        panels
    }
    pub(super) fn item_at(&self, point: Point) -> Option<(usize, usize)> {
        let panels = self.panels();
        panels.iter().enumerate().rev().find_map(|(depth, panel)| {
            if !panel.rect.contains(point) {
                return None;
            }
            panel
                .rows
                .iter()
                .find_map(|(index, rect)| rect.contains(point).then_some((depth, *index)))
        })
    }
    pub(super) fn select_item(&mut self, depth: usize, index: usize) {
        let Some(item) = self
            .items_at_depth(depth)
            .and_then(|items| items.get(index))
        else {
            return;
        };
        let key = (!item.separator && !item.disabled).then(|| item.key.clone());
        let branch = key.is_some() && !item.children.is_empty();
        let changed = self.selection_path.get(depth) != key.as_ref();
        self.selection_path.truncate(depth);
        if let Some(key) = key {
            self.selection_path.push(key);
        }
        self.focused_depth = depth;
        self.expanded_depth = depth + usize::from(branch);
        if changed {
            self.scroll_offsets.truncate(depth + 1);
        }
    }
    pub(super) fn selected_command(&self, depth: usize, index: usize) -> Option<String> {
        let item = self.items_at_depth(depth)?.get(index)?;
        if item.separator || item.disabled || !item.children.is_empty() {
            return None;
        }
        Some(item.command.clone().unwrap_or_else(|| {
            if item.key.contains('/') {
                item.key.clone()
            } else {
                self.selection_path
                    .iter()
                    .take(depth)
                    .map(String::as_str)
                    .chain(std::iter::once(item.key.as_str()))
                    .collect::<Vec<_>>()
                    .join("/")
            }
        }))
    }
    /// 返回当前可见命令行的世界逻辑矩形，供宿主与自动化使用同一真实几何。
    pub fn command_rect(&self, command: &str) -> Option<Rect> {
        if !self.open {
            return None;
        }
        self.panels().iter().enumerate().find_map(|(depth, panel)| {
            panel.rows.iter().find_map(|(index, rect)| {
                (self.selected_command(depth, *index).as_deref() == Some(command))
                    .then(|| self.transform.local_rect_to_world(*rect))
            })
        })
    }
    pub(super) fn scroll_menu(&mut self, point: Point, delta: f32) {
        let target = self
            .panels()
            .iter()
            .enumerate()
            .rev()
            .find(|(_, panel)| panel.rect.contains(point))
            .map(|(depth, panel)| (depth, panel.scroll, panel.max_scroll));
        if let Some((depth, offset, maximum)) = target {
            self.scroll_offsets.resize(depth + 1, 0.0);
            self.scroll_offsets[depth] = (offset + delta).clamp(0.0, maximum);
            self.selection_path.truncate(depth);
            self.focused_depth = depth;
            self.expanded_depth = depth;
        }
    }
    pub(super) fn ensure_keyboard_visible(&mut self) {
        let depth = self.focused_depth;
        let Some(items) = self.items_at_depth(depth) else {
            return;
        };
        let Some(index) = items
            .iter()
            .position(|item| self.selection_path.get(depth) == Some(&item.key))
        else {
            return;
        };
        let Some(panel) = self.panels().into_iter().nth(depth) else {
            return;
        };
        let start = items[..index]
            .iter()
            .map(|item| self.row_height(item))
            .sum::<f32>();
        let end = start + self.row_height(&items[index]);
        let height = (panel.rect.height - 8.0).max(1.0);
        let next = if start < panel.scroll {
            start
        } else if end > panel.scroll + height {
            end - height
        } else {
            panel.scroll
        };
        let maximum = panel.max_scroll;
        self.scroll_offsets.resize(depth + 1, 0.0);
        self.scroll_offsets[depth] = next.clamp(0.0, maximum);
    }
}
