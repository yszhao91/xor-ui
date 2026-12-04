//! 逐级菜单滚动只保存偏移，所有矩形从原树和窗口布局重算。
use super::*;
use crate::navigation::menu_hierarchy::row_height;

impl Menu {
    pub(super) fn scroll_panel(&mut self, point: Point, delta: f32) -> bool {
        let panels = self.open_panels();
        let Some((depth, panel)) = panels
            .iter()
            .enumerate()
            .rev()
            .find(|(_, p)| p.rect.contains(point))
        else {
            return false;
        };
        let offset = (panel.scroll_offset + delta).clamp(0.0, panel.max_scroll);
        drop(panels);
        self.scroll_offsets.resize(depth + 1, 0.0);
        self.scroll_offsets[depth] = offset;
        self.open_path.truncate(depth);
        self.hovered_key = None;
        self.focused_panel = depth;
        true
    }

    pub(super) fn ensure_selection_visible(&mut self) {
        let depth = self.focused_panel;
        let items = self.items_at_depth(depth);
        let Some(index) = items
            .iter()
            .position(|item| Some(item.key.as_str()) == self.hovered_key.as_deref())
        else {
            return;
        };
        let start = items[..index].iter().map(row_height).sum::<f32>();
        let end = start + row_height(&items[index]);
        let panels = self.open_panels();
        let Some(panel) = panels.get(depth) else {
            return;
        };
        let height = (panel.rect.height - 8.0).max(1.0);
        let offset = panel.scroll_offset;
        let next = if start < offset {
            start
        } else if end > offset + height {
            end - height
        } else {
            offset
        };
        let next = next.clamp(0.0, panel.max_scroll);
        drop(panels);
        self.scroll_offsets.resize(depth + 1, 0.0);
        self.scroll_offsets[depth] = next;
    }
}
