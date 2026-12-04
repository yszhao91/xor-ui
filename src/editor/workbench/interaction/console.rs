//! Console 过滤、清屏与滚动交互。

use super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn handle_console_click(
        &self,
        point: Point,
        rect: Rect,
    ) -> bool {
        if panels::console_clear_rect(rect).contains(point) {
            self.with_state(|state| state.console.clear_entries());
            return true;
        }
        if panels::console_history_rect(rect).contains(point) {
            self.with_state(|state| {
                state.console_input.set_value("history");
                if let Some(command) = state.submit_console_input() {
                    state
                        .host_commands
                        .push(EditorWorkbenchCommand::new("console/execute").with_payload(command));
                }
            });
            return true;
        }
        false
    }
}
