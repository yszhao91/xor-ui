use super::*;

#[test]
fn focus_loss_cancels_stale_composition_modifiers_and_click_pair() {
    let mut adapter = WinitEventAdapter {
        modifiers: ModifiersState::CONTROL | ModifiersState::SHIFT,
        pressed_pointer: Some((PointerButton::Left, Point::default())),
        ..Default::default()
    };
    adapter.translate(&WinitEvent::Ime(Ime::Preedit("ni".to_string(), None)));
    adapter.translate(&WinitEvent::Focused(false));
    adapter.translate(&WinitEvent::Focused(true));
    assert!(adapter.accepts_keyboard_text(ElementState::Pressed));
    assert_eq!(adapter.modifiers, ModifiersState::default());
    assert_eq!(
        adapter.release_pointer_phase(PointerButton::Left),
        PointerPhase::Up
    );
}

#[test]
fn named_space_uses_the_single_keyboard_path() {
    assert_eq!(
        map_named_key(&Key::Named(NamedKey::Space)),
        Some(KeyCode::Space)
    );
    assert_eq!(
        map_named_key(&Key::Character(" ".into())),
        None,
        "字符键应由 WindowEvent::KeyboardInput.text 生成 Text 事件"
    );
}

#[test]
fn command_shortcuts_fall_back_to_physical_letter_keys() {
    use winit::keyboard::KeyCode as WinitKeyCode;

    assert_eq!(
        map_physical_shortcut_key(PhysicalKey::Code(WinitKeyCode::KeyZ)),
        Some(KeyCode::Z)
    );
    assert_eq!(
        map_physical_shortcut_key(PhysicalKey::Code(WinitKeyCode::KeyC)),
        Some(KeyCode::C)
    );
    assert_eq!(
        map_physical_shortcut_key(PhysicalKey::Code(WinitKeyCode::KeyV)),
        Some(KeyCode::V)
    );
}

#[test]
fn ime_enabled_does_not_suppress_plain_text_until_composition_starts() {
    let mut adapter = WinitEventAdapter::default();
    adapter.translate(&WinitEvent::Ime(Ime::Enabled));
    assert!(adapter.accepts_keyboard_text(ElementState::Pressed));

    adapter.translate(&WinitEvent::Ime(Ime::Preedit(
        "ni".to_string(),
        Some((0, 2)),
    )));
    assert!(!adapter.accepts_keyboard_text(ElementState::Pressed));

    adapter.translate(&WinitEvent::Ime(Ime::Commit("你".to_string())));
    assert!(adapter.accepts_keyboard_text(ElementState::Pressed));
}

#[test]
fn adapter_distinguishes_click_from_drag_release() {
    let mut adapter = WinitEventAdapter::default();
    adapter.pointer_position = Point::new(20.0, 20.0);
    adapter.pressed_pointer = Some((PointerButton::Left, adapter.pointer_position));
    assert_eq!(
        adapter.release_pointer_phase(PointerButton::Left),
        PointerPhase::Click
    );

    adapter.pointer_position = Point::new(80.0, 60.0);
    adapter.pressed_pointer = Some((PointerButton::Left, Point::new(20.0, 20.0)));
    assert_eq!(
        adapter.release_pointer_phase(PointerButton::Left),
        PointerPhase::Up
    );
    assert_eq!(
        adapter.release_pointer_phase(PointerButton::Left),
        PointerPhase::Up,
        "没有配对按下的释放不能伪造成点击"
    );
}
