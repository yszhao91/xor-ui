//! winit 原生事件到 xor-ui 单一逻辑事件的转换。

use winit::event::{
    ElementState, Ime, MouseButton as WinitMouseButton, MouseScrollDelta, WindowEvent as WinitEvent,
};
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};

use super::super::interaction::{
    ImeEvent, KeyCode, KeyboardEvent, KeyboardEventType, PointerButton, PointerEvent,
    PointerModifiers, PointerPhase, TextEvent, UiEvent, WheelEvent, WheelType, WindowEvent,
};
use super::super::renderer::Point;
mod wheel;

/// 有状态的 winit 适配器。每个原生事件至多产生一个逻辑事件，防止文本键、
/// IME 与快捷键被重复处理。
#[derive(Debug)]
pub struct WinitEventAdapter {
    modifiers: ModifiersState,
    ime_composing: bool,
    pointer_position: Point,
    pressed_pointer: Option<(PointerButton, Point)>,
    scale_factor: f64,
}

impl Default for WinitEventAdapter {
    fn default() -> Self {
        Self {
            modifiers: ModifiersState::default(),
            ime_composing: false,
            pointer_position: Point::default(),
            pressed_pointer: None,
            scale_factor: 1.0,
        }
    }
}

impl WinitEventAdapter {
    pub fn set_scale_factor(&mut self, scale_factor: f64) {
        self.scale_factor = scale_factor.max(0.1);
    }

    fn accepts_keyboard_text(&self, state: ElementState) -> bool {
        state == ElementState::Pressed && !self.ime_composing
    }

    fn pointer_modifiers(&self) -> PointerModifiers {
        PointerModifiers {
            ctrl: self.modifiers.control_key(),
            shift: self.modifiers.shift_key(),
            alt: self.modifiers.alt_key(),
            meta: self.modifiers.super_key(),
        }
    }

    fn release_pointer_phase(&mut self, button: PointerButton) -> PointerPhase {
        let clicked = self.pressed_pointer.is_some_and(|(pressed, start)| {
            pressed == button
                && (start.x - self.pointer_position.x).abs() <= 4.0
                && (start.y - self.pointer_position.y).abs() <= 4.0
        });
        self.pressed_pointer = None;
        if clicked {
            PointerPhase::Click
        } else {
            PointerPhase::Up
        }
    }

    pub fn translate(&mut self, event: &WinitEvent) -> Option<UiEvent> {
        match event {
            WinitEvent::Focused(true) => Some(UiEvent::Window(WindowEvent::Focused)),
            WinitEvent::Focused(false) => {
                // 系统可能在其它窗口结束预编辑或释放修饰键，不能等待原窗口收到对应事件。
                self.modifiers = ModifiersState::default();
                self.ime_composing = false;
                self.pressed_pointer = None;
                Some(UiEvent::Window(WindowEvent::Unfocused))
            }
            WinitEvent::Resized(size) => Some(UiEvent::Window(WindowEvent::Resized {
                width: size.width,
                height: size.height,
            })),
            WinitEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.set_scale_factor(*scale_factor);
                Some(UiEvent::Window(WindowEvent::ScaleFactorChanged {
                    scale_factor: *scale_factor,
                }))
            }
            WinitEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                None
            }
            WinitEvent::CursorMoved { position, .. } => {
                self.pointer_position = Point::new(
                    (position.x / self.scale_factor) as f32,
                    (position.y / self.scale_factor) as f32,
                );
                Some(UiEvent::Pointer(PointerEvent {
                    x: self.pointer_position.x,
                    y: self.pointer_position.y,
                    button: PointerButton::Left,
                    event_type: PointerPhase::Move,
                    modifiers: self.pointer_modifiers(),
                }))
            }
            WinitEvent::CursorLeft { .. } => Some(UiEvent::Pointer(PointerEvent {
                x: self.pointer_position.x,
                y: self.pointer_position.y,
                button: self
                    .pressed_pointer
                    .map_or(PointerButton::Left, |(button, _)| button),
                event_type: PointerPhase::Leave,
                modifiers: self.pointer_modifiers(),
            })),
            WinitEvent::MouseInput { state, button, .. } => {
                let button = map_pointer_button(*button)?;
                let event_type = match state {
                    ElementState::Pressed => {
                        self.pressed_pointer = Some((button, self.pointer_position));
                        PointerPhase::Down
                    }
                    ElementState::Released => self.release_pointer_phase(button),
                };
                Some(UiEvent::Pointer(PointerEvent {
                    x: self.pointer_position.x,
                    y: self.pointer_position.y,
                    button,
                    event_type,
                    modifiers: self.pointer_modifiers(),
                }))
            }
            WinitEvent::MouseWheel { delta, pointer, .. } => {
                self.translate_wheel(delta, pointer.as_ref())
            }
            WinitEvent::KeyboardInput { event, .. } => {
                let event_type = match event.state {
                    ElementState::Pressed => KeyboardEventType::Down,
                    ElementState::Released => KeyboardEventType::Up,
                };

                if let Some(key) = map_named_key(&event.logical_key) {
                    return Some(UiEvent::Keyboard(KeyboardEvent {
                        key,
                        event_type,
                        ctrl: self.modifiers.control_key(),
                        shift: self.modifiers.shift_key(),
                        alt: self.modifiers.alt_key(),
                        meta: self.modifiers.super_key(),
                        repeat: event.repeat,
                    }));
                }

                let command_modifier = self.modifiers.control_key()
                    || self.modifiers.super_key()
                    || self.modifiers.alt_key();
                let shortcut_key = command_modifier.then(|| {
                    match &event.logical_key {
                        Key::Character(key) => KeyCode::from_name(key),
                        _ => None,
                    }
                    .or_else(|| map_physical_shortcut_key(event.physical_key))
                });
                if let Some(Some(key)) = shortcut_key {
                    return Some(UiEvent::Keyboard(KeyboardEvent {
                        key,
                        event_type,
                        ctrl: self.modifiers.control_key(),
                        shift: self.modifiers.shift_key(),
                        alt: self.modifiers.alt_key(),
                        meta: self.modifiers.super_key(),
                        repeat: event.repeat,
                    }));
                }

                // `Ime::Enabled` 只表示窗口允许输入法，不代表正在组合。
                if self.accepts_keyboard_text(event.state) {
                    return event
                        .text
                        .as_ref()
                        .filter(|text| !text.is_empty())
                        .map(|text| UiEvent::Text(TextEvent::new(text.to_string())));
                }
                None
            }
            WinitEvent::Ime(ime) => {
                let ime = match ime {
                    Ime::Enabled => {
                        self.ime_composing = false;
                        ImeEvent::Enabled
                    }
                    Ime::Preedit(text, cursor) => {
                        self.ime_composing = !text.is_empty();
                        ImeEvent::Preedit(text.clone(), cursor.map(|(_, end)| end))
                    }
                    Ime::Commit(text) => {
                        self.ime_composing = false;
                        ImeEvent::Commit(text.clone())
                    }
                    Ime::Disabled => {
                        self.ime_composing = false;
                        ImeEvent::Disabled
                    }
                };
                Some(UiEvent::Ime(ime))
            }
            _ => None,
        }
    }
}

fn map_pointer_button(button: WinitMouseButton) -> Option<PointerButton> {
    match button {
        WinitMouseButton::Left => Some(PointerButton::Left),
        WinitMouseButton::Right => Some(PointerButton::Right),
        WinitMouseButton::Middle => Some(PointerButton::Middle),
        _ => None,
    }
}

fn map_named_key(key: &Key) -> Option<KeyCode> {
    let Key::Named(named) = key else {
        return None;
    };
    match named {
        NamedKey::Escape => Some(KeyCode::Escape),
        NamedKey::Enter => Some(KeyCode::Enter),
        NamedKey::Tab => Some(KeyCode::Tab),
        NamedKey::Backspace => Some(KeyCode::Backspace),
        NamedKey::Delete => Some(KeyCode::Delete),
        NamedKey::Space => Some(KeyCode::Space),
        NamedKey::ArrowLeft => Some(KeyCode::Left),
        NamedKey::ArrowRight => Some(KeyCode::Right),
        NamedKey::ArrowUp => Some(KeyCode::Up),
        NamedKey::ArrowDown => Some(KeyCode::Down),
        NamedKey::Home => Some(KeyCode::Home),
        NamedKey::End => Some(KeyCode::End),
        NamedKey::PageUp => Some(KeyCode::PageUp),
        NamedKey::PageDown => Some(KeyCode::PageDown),
        NamedKey::F1 => Some(KeyCode::F1),
        NamedKey::F2 => Some(KeyCode::F2),
        NamedKey::F3 => Some(KeyCode::F3),
        NamedKey::F4 => Some(KeyCode::F4),
        NamedKey::F5 => Some(KeyCode::F5),
        NamedKey::F6 => Some(KeyCode::F6),
        NamedKey::F7 => Some(KeyCode::F7),
        NamedKey::F8 => Some(KeyCode::F8),
        NamedKey::F9 => Some(KeyCode::F9),
        NamedKey::F10 => Some(KeyCode::F10),
        NamedKey::F11 => Some(KeyCode::F11),
        NamedKey::F12 => Some(KeyCode::F12),
        _ => None,
    }
}

/// 命令快捷键在 IME 或非拉丁布局下使用物理字母键回退。
/// 普通文本不调用此函数，因此不会绕过平台文本与组合输入语义。
fn map_physical_shortcut_key(key: PhysicalKey) -> Option<KeyCode> {
    let PhysicalKey::Code(code) = key else {
        return None;
    };
    let name = format!("{code:?}");
    if name == "Backquote" {
        return Some(KeyCode::Backquote);
    }
    if name == "Comma" {
        return Some(KeyCode::Comma);
    }
    let letter = name.strip_prefix("Key")?;
    (letter.chars().count() == 1)
        .then(|| KeyCode::from_name(letter))
        .flatten()
}

#[cfg(test)]
mod tests;
