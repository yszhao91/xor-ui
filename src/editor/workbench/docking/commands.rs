//! 原工作台commands职责叶；不复制作者或布局。
use super::*;
impl EditorWorkbench {
    /// 执行由宿主或 AI 回送的纯工作台命令。
    pub fn apply_ui_command(&mut self, command: &EditorWorkbenchCommand) -> bool {
        if self.apply_workspace_command(&command.key) {
            return true;
        }
        match command.key.as_str() {
            "window/reset_layout" => {
                self.request_reset_dock_layout();
                true
            }
            key if key.starts_with("window/show/") => {
                let panel = self.canonical_view_key(key.trim_start_matches("window/show/"));
                let changed = self.show_panel(panel);
                if changed && panel == "terminal" && self.profile.terminal_enabled {
                    self.terminal_handle().request_start();
                }
                changed
            }
            _ => false,
        }
    }
}
