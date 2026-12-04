use super::*;

fn assert_point_near(actual: Option<Point>, expected: Point) {
    let actual = actual.expect("expected pointer position");
    assert!((actual.x - expected.x).abs() <= 0.001);
    assert!((actual.y - expected.y).abs() <= 0.001);
}

#[test]
fn control_interaction_releases_pressed_state_after_outside_up() {
    let mut interaction = ControlInteraction::new();
    assert_eq!(interaction.pointer_down(true), ControlEventOutcome::Pressed);
    assert!(interaction.pressed);
    assert_eq!(
        interaction.pointer_up(false),
        ControlEventOutcome::ReleasedOutside
    );
    assert!(!interaction.pressed);
}

#[cfg(feature = "experimental-api")]
#[test]
fn disabled_control_clears_transient_state() {
    let mut interaction = ControlInteraction::new();
    interaction.pointer_move(true);
    interaction.pointer_down(true);
    interaction.set_disabled(true);
    assert!(!interaction.hovered);
    assert!(!interaction.pressed);
    assert_eq!(interaction.pointer_up(true), ControlEventOutcome::None);
}

#[test]
fn ui_event_reports_pointer_position_for_pointer_variants() {
    let point = Point::new(12.0, 34.0);
    assert_point_near(UiEvent::pointer_move(point).pointer_position(), point);
    assert_point_near(
        UiEvent::Pointer(PointerEvent {
            x: point.x,
            y: point.y,
            button: PointerButton::Left,
            event_type: PointerPhase::Move,
            modifiers: PointerModifiers::default(),
        })
        .pointer_position(),
        point,
    );
    assert_point_near(
        UiEvent::Wheel(WheelEvent {
            modifiers: Default::default(),
            delta_x: 0.0,
            delta_y: 8.0,
            wheel_type: WheelType::Pixel,
            position: point,
        })
        .pointer_position(),
        point,
    );
    assert!(
        UiEvent::key_down(KeyCode::Enter)
            .pointer_position()
            .is_none()
    );
}

#[test]
fn ui_event_maps_mouse_type_and_button_for_legacy_and_structured_events() {
    let point = Point::new(12.0, 34.0);
    assert_eq!(
        UiEvent::pointer_click(point).pointer_phase(),
        Some(PointerPhase::Click)
    );
    assert_eq!(
        UiEvent::pointer_click(point).pointer_button(),
        Some(PointerButton::Left)
    );
    assert!(UiEvent::pointer_click(point).is_primary_pointer_event(PointerPhase::Click));

    let right_down = UiEvent::Pointer(PointerEvent {
        x: point.x,
        y: point.y,
        button: PointerButton::Right,
        event_type: PointerPhase::Down,
        modifiers: PointerModifiers::default(),
    });
    assert_eq!(right_down.pointer_phase(), Some(PointerPhase::Down));
    assert_eq!(right_down.pointer_button(), Some(PointerButton::Right));
    assert!(right_down.is_pointer_event(PointerPhase::Down));
    assert!(right_down.is_pointer_button_event(PointerPhase::Down, PointerButton::Right));
    assert!(!right_down.is_primary_pointer_event(PointerPhase::Down));
}

#[test]
fn ime_session_suppresses_shortcuts_while_composing() {
    let mut ime = ImeSession::new();
    ime.handle_ime_event(&ImeEvent::Preedit("ni".to_string(), Some(2)));
    assert!(ime.is_composing());
    assert_eq!(ime.cursor, Some(2));
    ime.handle_ime_event(&ImeEvent::Commit("你".to_string()));
    assert!(!ime.is_composing());
    assert_eq!(ime.cursor, None);
}

#[test]
fn committed_text_unifies_plain_text_and_ime_commit_only() {
    let plain = UiEvent::Text(TextEvent::new("a/β"));
    let commit = UiEvent::Ime(ImeEvent::Commit("中文🚀".to_string()));
    let preedit = UiEvent::Ime(ImeEvent::Preedit("zhong".to_string(), Some(5)));

    assert_eq!(plain.committed_text(), Some("a/β"));
    assert_eq!(commit.committed_text(), Some("中文🚀"));
    assert_eq!(preedit.committed_text(), None);
}
