//! Output Log 的过滤、清空、自动跟随与滚动交互。

use super::super::*;
mod menu;
mod selection;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn handle_output_log_click(
        &self,
        point: Point,
        rect: Rect,
    ) -> bool {
        if panels::output_log_clear_rect(rect).contains(point) {
            self.with_state(|state| state.output_log.clear());
            return true;
        }
        if panels::output_log_follow_rect(rect).contains(point) {
            self.with_state(|state| state.output_log.toggle_follow_tail());
            return true;
        }
        let Some(level) = panels::output_log_filter_rects(rect)
            .into_iter()
            .find_map(|(level, bounds)| bounds.contains(point).then_some(level))
        else {
            return false;
        };
        self.with_state(|state| state.output_log.toggle_level(level));
        true
    }
}
