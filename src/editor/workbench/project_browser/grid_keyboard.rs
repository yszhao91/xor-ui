//! 图标网格按列导航并滚动到选区，文件与目录的打开仍由同一Enter路由处理。
use super::*;
impl EditorWorkbench {
    pub(super) fn navigate_resource_grid(&self, key: KeyCode) -> bool {
        if !matches!(
            key,
            KeyCode::Up
                | KeyCode::Down
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::Home
                | KeyCode::End
        ) {
            return false;
        }
        let Some(rect) = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(id, r)| (id == "project").then_some(Self::dock_content_rect(r)))
        else {
            return false;
        };
        let body = rendering::body_rect(rect, true);
        let columns = grid::columns(body);
        self.with_state(|s| {
            let b = &mut s.project_browser;
            let Some(page) = b.pages.get(&b.current) else {
                return;
            };
            if page.entries.is_empty() {
                return;
            }
            let current = b
                .selected
                .as_ref()
                .and_then(|p| page.entries.iter().position(|e| &e.path == p))
                .unwrap_or(0);
            let index = match key {
                KeyCode::Home => 0,
                KeyCode::End => page.entries.len() - 1,
                KeyCode::Left => current.saturating_sub(1),
                KeyCode::Right => (current + 1).min(page.entries.len() - 1),
                KeyCode::Up => current.saturating_sub(columns),
                _ => (current + columns).min(page.entries.len() - 1),
            };
            b.selected = Some(page.entries[index].path.clone());
            let row = index / columns;
            let capacity = (body.height / grid::STEP).floor().max(1.0) as usize;
            if row < b.grid_row {
                b.grid_row = row;
            } else if row >= b.grid_row + capacity {
                b.grid_row = row + 1 - capacity;
            }
        });
        true
    }
}
