//! 宿主快捷键数据：按键、作用模式、选择前置条件与显示提示共用一个合同。

use xor_ui::core::KeyCode;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorCommandShortcut {
    pub key: KeyCode,
    pub ctrl_or_meta: bool,
    pub shift: bool,
    pub command: &'static str,
    pub modes: &'static [&'static str],
    pub requires_selection: bool,
    pub allow_repeat: bool,
    pub viewport_only: bool,
    pub hint: Option<&'static str>,
}

impl EditorCommandShortcut {
    pub const fn new(key: KeyCode, command: &'static str) -> Self {
        Self {
            key,
            command,
            ctrl_or_meta: false,
            shift: false,
            modes: &[],
            requires_selection: false,
            allow_repeat: false,
            viewport_only: false,
            hint: None,
        }
    }

    pub const fn command(key: KeyCode, shift: bool, command: &'static str) -> Self {
        Self {
            ctrl_or_meta: true,
            shift,
            ..Self::new(key, command)
        }
    }

    pub const fn shifted(key: KeyCode, command: &'static str) -> Self {
        Self {
            shift: true,
            ..Self::new(key, command)
        }
    }

    /// 空模式集合代表通用命令，非空集合只在声明的模式中有效。
    pub const fn in_modes(mut self, modes: &'static [&'static str]) -> Self {
        self.modes = modes;
        self
    }

    pub const fn needs_selection(mut self) -> Self {
        self.requires_selection = true;
        self
    }

    /// 只给导航和微调开放自动重复，创作、删除和模式退出默认不重复。
    pub const fn repeatable(mut self) -> Self {
        self.allow_repeat = true;
        self
    }

    pub const fn in_viewport(mut self) -> Self {
        self.viewport_only = true;
        self
    }

    pub const fn hint(mut self, hint: &'static str) -> Self {
        self.hint = Some(hint);
        self
    }

    pub fn matches(self, key: KeyCode, ctrl_or_meta: bool, shift: bool) -> bool {
        self.key == key && self.ctrl_or_meta == ctrl_or_meta && self.shift == shift
    }

    pub fn allows_mode(self, mode: &str) -> bool {
        self.modes.is_empty() || self.modes.contains(&mode)
    }

    /// 提示与实际分派同样先筛模式、再取同键首个绑定；被遮蔽的兼容键不能冒充可用键。
    pub fn for_command(bindings: &[Self], command: &str, mode: &str) -> Option<Self> {
        bindings.iter().copied().find(|candidate| {
            candidate.command == command
                && candidate.allows_mode(mode)
                && bindings
                    .iter()
                    .find(|binding| {
                        binding.matches(candidate.key, candidate.ctrl_or_meta, candidate.shift)
                            && binding.allows_mode(mode)
                    })
                    .is_some_and(|binding| binding.command == command)
        })
    }
}
