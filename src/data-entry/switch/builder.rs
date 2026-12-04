//! 原所有者的builder职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Default)]
pub struct SwitchBuilder {
    pub(super) config: SwitchConfig,
}

impl SwitchBuilder {
    pub fn new() -> Self {
        Self {
            config: SwitchConfig::default(),
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.config.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.config.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.config.loading = loading;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.config.size = size;
        self
    }

    pub fn checked_children(mut self, text: impl Into<String>) -> Self {
        self.config.checked_children = Some(text.into());
        self
    }

    pub fn unchecked_children(mut self, text: impl Into<String>) -> Self {
        self.config.unchecked_children = Some(text.into());
        self
    }

    pub fn checked_icon(mut self, icon: SemanticIcon) -> Self {
        self.config.checked_icon = Some(icon);
        self
    }

    pub fn unchecked_icon(mut self, icon: SemanticIcon) -> Self {
        self.config.unchecked_icon = Some(icon);
        self
    }

    pub fn build(self) -> Switch {
        Switch::new(self.config)
    }
}
