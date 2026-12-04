//! 原所有者的control职责；复用同一模型和执行合同。
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlEventOutcome {
    None,
    HoverChanged(bool),
    Pressed,
    Clicked,
    ReleasedOutside,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ControlInteraction {
    pub hovered: bool,
    pub pressed: bool,
    pub disabled: bool,
}

impl ControlInteraction {
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(feature = "experimental-api")]
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.hovered = false;
            self.pressed = false;
        }
    }

    pub fn reset_transient(&mut self) {
        self.hovered = false;
        self.pressed = false;
    }

    pub fn pointer_move(&mut self, inside: bool) -> ControlEventOutcome {
        if self.disabled {
            return ControlEventOutcome::None;
        }
        if self.hovered != inside {
            self.hovered = inside;
            if !inside {
                self.pressed = false;
            }
            ControlEventOutcome::HoverChanged(inside)
        } else {
            ControlEventOutcome::None
        }
    }

    pub fn pointer_down(&mut self, inside: bool) -> ControlEventOutcome {
        if self.disabled || !inside {
            return ControlEventOutcome::None;
        }
        self.pressed = true;
        ControlEventOutcome::Pressed
    }

    pub fn pointer_up(&mut self, inside: bool) -> ControlEventOutcome {
        if self.disabled || !self.pressed {
            self.pressed = false;
            return ControlEventOutcome::None;
        }
        self.pressed = false;
        if inside {
            ControlEventOutcome::Clicked
        } else {
            ControlEventOutcome::ReleasedOutside
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) struct ImeSession {
    pub enabled: bool,
    pub preedit: Option<String>,
    pub cursor: Option<usize>,
}

impl ImeSession {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn is_composing(&self) -> bool {
        self.preedit.as_deref().is_some_and(|text| !text.is_empty())
    }

    pub(crate) fn clear(&mut self) {
        self.preedit = None;
        self.cursor = None;
    }

    pub(crate) fn handle_ime_event(&mut self, event: &ImeEvent) {
        match event {
            ImeEvent::Enabled => {
                self.enabled = true;
            }
            ImeEvent::Preedit(text, cursor) => {
                self.preedit = if text.is_empty() {
                    None
                } else {
                    Some(text.clone())
                };
                self.cursor = *cursor;
            }
            ImeEvent::Commit(_) => {
                self.clear();
            }
            ImeEvent::Disabled => {
                self.enabled = false;
                self.clear();
            }
        }
    }
}
