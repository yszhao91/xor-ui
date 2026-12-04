//! 原所有者的keyboard职责；复用同一模型和执行合同。
use super::*;

/// Text committed by the platform outside an IME composition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEvent {
    pub text: String,
}

impl TextEvent {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

#[derive(Debug, Clone)]
pub struct KeyboardEvent {
    pub key: KeyCode,
    pub event_type: KeyboardEventType,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
    /// 是否由操作系统按键自动重复产生。
    pub repeat: bool,
}

impl KeyboardEvent {
    pub fn new(key: KeyCode, event_type: KeyboardEventType) -> Self {
        Self {
            key,
            event_type,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            repeat: false,
        }
    }

    pub fn is_down(&self) -> bool {
        matches!(self.event_type, KeyboardEventType::Down)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardEventType {
    Down,
    Up,
}

#[derive(Debug, Clone)]
pub struct FocusEvent {
    pub target_id: String,
}

#[derive(Debug, Clone)]
pub struct BlurEvent {
    pub target_id: String,
}

#[derive(Debug, Clone)]
pub enum ImeEvent {
    /// IME启用
    Enabled,
    /// IME预编辑（用户正在输入但未确认，如拼音）
    Preedit(String, Option<usize>), // (预编辑文本, 光标位置)
    /// IME提交最终文本
    Commit(String),
    /// IME禁用
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifierKey {
    Ctrl,
    Shift,
    Alt,
    Meta,
}
