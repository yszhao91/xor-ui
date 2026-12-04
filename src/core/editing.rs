//! 通用文字编辑意图与可用性；历史、剪贴板和业务提交仍归原控件。
use super::{Component, ComponentId, KeyCode, KeyboardEvent, KeyboardEventType, UiEvent};

/// 菜单动作不是物理按键，终端 Copy 不能退化为 Ctrl+C 中断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditCommand {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Delete,
}

/// Some 状态表示该焦点拥有文字动作；禁用动作不能落到场景作者。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextEditState {
    pub undo: bool,
    pub redo: bool,
    pub cut: bool,
    pub copy: bool,
    pub paste: bool,
    pub select_all: bool,
    pub delete: bool,
}
impl TextEditState {
    /// 读取同一状态，供菜单和实际执行共同准入。
    pub fn enabled(self, command: EditCommand) -> bool {
        match command {
            EditCommand::Undo => self.undo,
            EditCommand::Redo => self.redo,
            EditCommand::Cut => self.cut,
            EditCommand::Copy => self.copy,
            EditCommand::Paste => self.paste,
            EditCommand::SelectAll => self.select_all,
            EditCommand::Delete => self.delete,
        }
    }
}
impl EditCommand {
    /// 领域回退仍使用原菜单命令键，不模拟可能触发其它语义的快捷键。
    pub(crate) fn menu_key(self) -> &'static str {
        match self {
            Self::Undo => "edit/undo",
            Self::Redo => "edit/redo",
            Self::Cut => "edit/cut",
            Self::Copy => "edit/copy",
            Self::Paste => "edit/paste",
            Self::SelectAll => "edit/select_all",
            Self::Delete => "edit/delete",
        }
    }
    pub(crate) fn from_key(key: &str) -> Option<Self> {
        Some(match key.strip_prefix("edit/").unwrap_or(key) {
            "undo" => Self::Undo,
            "redo" => Self::Redo,
            "cut" => Self::Cut,
            "copy" => Self::Copy,
            "paste" => Self::Paste,
            "select_all" => Self::SelectAll,
            "delete" => Self::Delete,
            _ => return None,
        })
    }
    /// Input 复用原按键/剪贴板解释；终端按明确意图处理，不能调用此映射。
    pub(crate) fn input_event(self) -> UiEvent {
        use super::ClipboardEvent;
        let key = match self {
            Self::Copy => return UiEvent::Clipboard(ClipboardEvent::Copy),
            Self::Cut => return UiEvent::Clipboard(ClipboardEvent::Cut),
            Self::Undo => KeyCode::Z,
            Self::Redo => KeyCode::Y,
            Self::Paste => KeyCode::V,
            Self::SelectAll => KeyCode::A,
            Self::Delete => KeyCode::Delete,
        };
        let mut event = KeyboardEvent::new(key, KeyboardEventType::Down);
        event.ctrl = self != Self::Delete;
        UiEvent::Keyboard(event)
    }
}

/// 只查询原可见组件树的实际焦点，不从活动 Tab 猜测文字目标。
pub(crate) fn state_for_target(
    component: &mut dyn Component,
    target: ComponentId,
) -> Option<TextEditState> {
    if component
        .focus_registration()
        .is_some_and(|focus| focus.id == target)
        && let Some(state) = component.text_edit_state()
    {
        return Some(state);
    }
    let mut result = None;
    component.visit_children_mut(&mut |child| {
        if result.is_none() {
            result = state_for_target(child, target);
        }
    });
    result
}

#[cfg(test)]
mod tests;
