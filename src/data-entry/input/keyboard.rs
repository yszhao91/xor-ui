//! 原输入键盘编辑与密码剪贴板隔离。
use super::*;
impl Input {
    pub(super) fn handle_keyboard(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        keyboard: &KeyboardEvent,
    ) -> bool {
        self.click_selection.break_series();
        if self.ime_state.preedit.is_some() {
            return true;
        }
        let shortcut = keyboard.ctrl || keyboard.meta;
        if self.config.read_only
            && (matches!(
                keyboard.key,
                KeyCode::Backspace | KeyCode::Delete | KeyCode::Space
            ) || (shortcut
                && matches!(
                    keyboard.key,
                    KeyCode::X | KeyCode::V | KeyCode::Z | KeyCode::Y
                ))
                || (keyboard.key == KeyCode::Enter
                    && self.config.input_type == InputType::Textarea))
        {
            return true;
        }
        if self.config.input_type == InputType::Password
            && shortcut
            && matches!(keyboard.key, KeyCode::C | KeyCode::X)
        {
            return true;
        }
        match keyboard.key {
            KeyCode::Z if shortcut && !keyboard.alt => {
                if keyboard.shift {
                    self.redo_text();
                } else {
                    self.undo_text();
                }
            }
            KeyCode::Y if shortcut && !keyboard.alt => {
                self.redo_text();
            }
            KeyCode::A if shortcut => self.select_all(),
            KeyCode::C if shortcut => {
                if let Some(text) = self.selected_text() {
                    ctx.write_clipboard_text(text);
                }
            }
            KeyCode::X if shortcut => {
                if let Some(text) = self.selected_text() {
                    ctx.write_clipboard_text(text);
                    self.delete_selection();
                }
            }
            KeyCode::V if shortcut => ctx.request_clipboard_text(),
            // winit 将空格报告为 NamedKey::Space，而不是 Text 事件。输入框必须在
            // 这里接管普通空格，同时保留 Ctrl/Command+Space 给系统输入法切换。
            KeyCode::Space if !shortcut && !keyboard.alt => self.insert_text(" "),
            KeyCode::Backspace => {
                if shortcut {
                    self.delete_word(true);
                    return true;
                }
                if !self.delete_selection() && self.cursor_position > 0 {
                    self.text_graphemes.remove(self.cursor_position - 1);
                    self.cursor_position -= 1;
                    self.sync_value();
                }
            }
            KeyCode::Delete => {
                if shortcut {
                    self.delete_word(false);
                    return true;
                }
                if !self.delete_selection() && self.cursor_position < self.text_graphemes.len() {
                    self.text_graphemes.remove(self.cursor_position);
                    self.sync_value();
                }
            }
            KeyCode::Left => self.move_horizontal(true, shortcut, keyboard.shift),
            KeyCode::Right => self.move_horizontal(false, shortcut, keyboard.shift),
            KeyCode::Home => self.set_cursor(0, keyboard.shift),
            KeyCode::End => self.set_cursor(self.text_graphemes.len(), keyboard.shift),
            KeyCode::Enter if self.config.input_type == InputType::Textarea => {
                self.insert_text("\n")
            }
            KeyCode::Escape => self.clear_selection(),
            _ => return false,
        }
        true
    }
}
