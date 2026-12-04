//! VS Code 工作台级快捷键优先于终端/正文输入，编辑快捷键仍由各控件拥有。
use super::*;
#[cfg(test)]
mod tests;

// 命令、按键和提示使用同一声明，菜单不能显示另一套不可执行的绑定。
const SHORTCUTS: &[(KeyCode, bool, bool, bool, &str, &str)] = &[
    (
        KeyCode::I,
        true,
        false,
        true,
        "window/ai_assistant",
        "Ctrl+Alt+I",
    ),
    (
        KeyCode::Backquote,
        true,
        true,
        false,
        "terminal/new",
        "Ctrl+Shift+`",
    ),
    (
        KeyCode::PageDown,
        true,
        false,
        true,
        "workspace/next",
        "Ctrl+Alt+PageDown",
    ),
    (
        KeyCode::PageUp,
        true,
        false,
        true,
        "workspace/previous",
        "Ctrl+Alt+PageUp",
    ),
    (
        KeyCode::F1,
        false,
        false,
        false,
        "help/command_palette",
        "F1",
    ),
    (
        KeyCode::P,
        true,
        true,
        false,
        "help/command_palette",
        "Ctrl+Shift+P",
    ),
    (
        KeyCode::B,
        true,
        false,
        false,
        "window/toggle_primary_sidebar",
        "Ctrl+B",
    ),
    (
        KeyCode::B,
        true,
        false,
        true,
        "window/toggle_secondary_sidebar",
        "Ctrl+Alt+B",
    ),
    (
        KeyCode::J,
        true,
        false,
        false,
        "window/toggle_panel",
        "Ctrl+J",
    ),
    (
        KeyCode::Comma,
        true,
        false,
        false,
        "edit/editor_settings",
        "Ctrl+,",
    ),
    (
        KeyCode::Backquote,
        true,
        false,
        false,
        "terminal/toggle",
        "Ctrl+`",
    ),
    (
        KeyCode::E,
        true,
        true,
        false,
        "window/focus_explorer",
        "Ctrl+Shift+E",
    ),
    (
        KeyCode::Y,
        true,
        true,
        false,
        "window/focus_console",
        "Ctrl+Shift+Y",
    ),
    (
        KeyCode::U,
        true,
        true,
        false,
        "window/focus_output",
        "Ctrl+Shift+U",
    ),
];

impl EditorWorkbench {
    /// 嵌入文档复用工作台绑定，前端不再维护第二份全局快捷键目录。
    pub fn workspace_shortcut_bindings() -> Vec<(String, String)> {
        SHORTCUTS
            .iter()
            .map(|entry| (entry.4.into(), entry.5.into()))
            .collect()
    }
    /// 仅已注册命令可重建原键事件，随后仍由原Runtime处理焦点、区域和终端。
    pub fn workspace_shortcut_event(command: &str) -> Option<UiEvent> {
        let entry = SHORTCUTS.iter().find(|entry| entry.4 == command)?;
        let mut event = crate::KeyboardEvent::new(entry.0, crate::KeyboardEventType::Down);
        event.ctrl = entry.1;
        event.shift = entry.2;
        event.alt = entry.3;
        Some(UiEvent::Keyboard(event))
    }

    /// 紧凑工作台的内置快捷键提示，与事件分发共享绑定声明。
    pub fn workspace_shortcut_hint(command: &str) -> Option<&'static str> {
        SHORTCUTS
            .iter()
            .rev()
            .find(|entry| entry.4 == command)
            .map(|entry| entry.5)
    }
    pub(in crate::editor::workbench) fn dispatch_workspace_key(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        if !self.profile.compact_shell || self.mode != WorkbenchMode::Main {
            return false;
        }
        let UiEvent::Keyboard(key) = event else {
            return false;
        };
        if !key.is_down() || key.repeat {
            return false;
        }
        let Some(binding) = SHORTCUTS.iter().find(|entry| {
            entry.0 == key.key
                && entry.1 == (key.ctrl || key.meta)
                && entry.2 == key.shift
                && entry.3 == key.alt
        }) else {
            return false;
        };
        let command = binding.4;
        if command.starts_with("workspace/") {
            self.queue_host_command(EditorWorkbenchCommand::new(command));
            ctx.request_redraw();
            return true;
        }
        if !self.apply_region_command(ctx, command) && !self.apply_terminal_command(ctx, command) {
            self.apply_menu_result(ctx, Some(command.into()), None);
        }
        ctx.request_redraw();
        true
    }
}
