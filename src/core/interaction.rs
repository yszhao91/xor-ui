//! Interaction management

use crate::core::renderer::Point;
use serde::{Deserialize, Serialize};

// Event types
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum UiEvent {
    Pointer(PointerEvent),
    Keyboard(KeyboardEvent),
    Touch(TouchEvent),
    Focus(FocusEvent),
    Blur(BlurEvent),
    Ime(ImeEvent),             // IME输入法事件
    Window(WindowEvent),       // 窗口事件
    Wheel(WheelEvent),         // 滚轮事件
    Clipboard(ClipboardEvent), // 剪贴板事件
    /// 菜单文字动作沿原组件事件路径执行，不伪造终端物理按键。
    Edit(super::EditCommand),
    /// Text committed without an active IME composition.
    Text(TextEvent),
}

impl UiEvent {
    pub fn pointer_position(&self) -> Option<Point> {
        match self {
            UiEvent::Pointer(pointer) => Some(Point::new(pointer.x, pointer.y)),
            UiEvent::Touch(touch) => touch
                .touches
                .first()
                .map(|touch| Point::new(touch.x, touch.y)),
            UiEvent::Wheel(wheel) => Some(wheel.position),
            _ => None,
        }
    }

    pub fn pointer_phase(&self) -> Option<PointerPhase> {
        match self {
            UiEvent::Pointer(pointer) => Some(pointer.event_type),
            _ => None,
        }
    }

    pub fn pointer_button(&self) -> Option<PointerButton> {
        match self {
            UiEvent::Pointer(pointer) => Some(pointer.button),
            _ => None,
        }
    }

    /// 返回指针事件发生时的平台修饰键快照。
    pub fn pointer_modifiers(&self) -> PointerModifiers {
        match self {
            UiEvent::Pointer(pointer) => pointer.modifiers,
            UiEvent::Wheel(wheel) => wheel.modifiers,
            _ => PointerModifiers::default(),
        }
    }

    pub fn is_primary_pointer_event(&self, event_type: PointerPhase) -> bool {
        self.is_pointer_button_event(event_type, PointerButton::Left)
    }

    pub fn is_pointer_button_event(&self, event_type: PointerPhase, button: PointerButton) -> bool {
        self.pointer_phase() == Some(event_type) && self.pointer_button() == Some(button)
    }

    pub fn is_pointer_event(&self, event_type: PointerPhase) -> bool {
        self.pointer_phase() == Some(event_type)
    }

    pub fn key_code(&self) -> Option<KeyCode> {
        match self {
            UiEvent::Keyboard(keyboard) => Some(keyboard.key),
            _ => None,
        }
    }

    pub fn is_key_down(&self, key: KeyCode) -> bool {
        matches!(
            self,
            UiEvent::Keyboard(KeyboardEvent {
                event_type: KeyboardEventType::Down,
                ..
            })
        ) && self.key_code() == Some(key)
    }

    /// 返回平台已经提交、可以进入文本语义层的内容。
    ///
    /// 普通键盘字符来自 `Text`，输入法候选确认来自 `Ime::Commit`；预编辑内容
    /// 只用于候选展示，不能提前写入控件值。
    pub fn committed_text(&self) -> Option<&str> {
        match self {
            UiEvent::Text(text) => Some(&text.text),
            UiEvent::Ime(ImeEvent::Commit(text)) => Some(text),
            _ => None,
        }
    }

    pub fn pointer_move(point: Point) -> Self {
        Self::pointer(point, PointerButton::Left, PointerPhase::Move)
    }

    pub fn pointer_down(point: Point) -> Self {
        Self::pointer(point, PointerButton::Left, PointerPhase::Down)
    }

    pub fn pointer_up(point: Point) -> Self {
        Self::pointer(point, PointerButton::Left, PointerPhase::Up)
    }

    pub fn pointer_click(point: Point) -> Self {
        Self::pointer(point, PointerButton::Left, PointerPhase::Click)
    }

    pub fn pointer_double_click(point: Point) -> Self {
        Self::pointer(point, PointerButton::Left, PointerPhase::DoubleClick)
    }

    pub fn pointer_enter() -> Self {
        Self::pointer(Point::default(), PointerButton::Left, PointerPhase::Enter)
    }

    pub fn pointer_leave() -> Self {
        Self::pointer(Point::default(), PointerButton::Left, PointerPhase::Leave)
    }

    pub fn pointer(point: Point, button: PointerButton, event_type: PointerPhase) -> Self {
        Self::pointer_with_modifiers(point, button, event_type, PointerModifiers::default())
    }

    /// 构造携带修饰键快照的指针事件。
    pub fn pointer_with_modifiers(
        point: Point,
        button: PointerButton,
        event_type: PointerPhase,
        modifiers: PointerModifiers,
    ) -> Self {
        UiEvent::Pointer(PointerEvent {
            x: point.x,
            y: point.y,
            button,
            event_type,
            modifiers,
        })
    }

    pub fn key_down(key: KeyCode) -> Self {
        UiEvent::Keyboard(KeyboardEvent::new(key, KeyboardEventType::Down))
    }

    pub fn key_up(key: KeyCode) -> Self {
        UiEvent::Keyboard(KeyboardEvent::new(key, KeyboardEventType::Up))
    }
}

#[derive(Debug, Clone)]
pub struct PointerEvent {
    pub x: f32,
    pub y: f32,
    pub button: PointerButton,
    pub event_type: PointerPhase,
    pub modifiers: PointerModifiers,
}

/// 指针事件发生时的平台修饰键状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointerModifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerPhase {
    Down,
    Up,
    Move,
    Enter,
    Leave,
    Click,
    DoubleClick,
}

#[derive(Debug, Clone)]
pub struct TouchEvent {
    pub touches: Vec<Touch>,
    pub event_type: TouchEventType,
}

#[derive(Debug, Clone)]
pub struct Touch {
    pub id: u64,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchEventType {
    Start,
    Move,
    End,
    Cancel,
}

// Interaction state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InteractionState {
    #[default]
    Normal,
    Hover,
    Active,
    Focus,
    Disabled,
}

#[path = "interaction/key_code.rs"]
mod key_code;
pub use key_code::KeyCode;

// IME (Input Method Editor) 事件

// 窗口事件

// 滚轮事件

// 剪贴板事件

#[cfg(test)]
#[path = "interaction/tests.rs"]
mod tests;

#[path = "interaction/control.rs"]
mod control;
pub use control::ControlEventOutcome;
pub use control::ControlInteraction;
pub(crate) use control::ImeSession;
#[path = "interaction/keyboard.rs"]
mod keyboard;
pub use keyboard::BlurEvent;
pub use keyboard::FocusEvent;
pub use keyboard::ImeEvent;
pub use keyboard::KeyboardEvent;
pub use keyboard::KeyboardEventType;
pub use keyboard::ModifierKey;
pub use keyboard::TextEvent;

#[path = "interaction/window.rs"]
mod window;
pub use window::ClipboardEvent;
pub use window::WheelEvent;
pub use window::WheelType;
pub use window::WindowEvent;
