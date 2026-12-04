//! 原MouseWheel事件入口回归：上下文不可被派发时光标/DPI/修饰键覆盖。
use super::*;
use winit::{
    dpi::PhysicalPosition,
    event::{DeviceId, TouchPhase},
};

fn wheel(pointer: Option<MouseWheelPointer>, delta: MouseScrollDelta) -> WinitEvent {
    WinitEvent::MouseWheel {
        device_id: DeviceId::dummy(),
        delta,
        phase: TouchPhase::Moved,
        pointer,
    }
}
fn context(scale_factor: f64, modifiers: ModifiersState) -> MouseWheelPointer {
    MouseWheelPointer {
        position: PhysicalPosition::new(300., 450.),
        scale_factor,
        modifiers,
    }
}
fn translated(adapter: &mut WinitEventAdapter, event: WinitEvent) -> WheelEvent {
    match adapter.translate(&event).unwrap() {
        UiEvent::Wheel(wheel) => wheel,
        _ => panic!("原滚轮入口只能返回一个Wheel"),
    }
}

#[test]
fn event_pointer_wins_over_old_cursor_without_creating_a_move_or_click() {
    let previous = Point::new(1., 2.);
    let mut adapter = WinitEventAdapter {
        pointer_position: previous,
        scale_factor: 2.,
        pressed_pointer: Some((PointerButton::Middle, previous)),
        ..Default::default()
    };
    let event = wheel(
        Some(context(1.5, ModifiersState::SHIFT)),
        MouseScrollDelta::LineDelta(0., 1.),
    );
    let actual = translated(&mut adapter, event);
    assert_eq!(actual.position, Point::new(200., 300.));
    assert!(actual.modifiers.shift);
    assert_eq!(actual.delta_y, 1.);
    assert_eq!(adapter.pointer_position, previous);
    assert_eq!(
        adapter.pressed_pointer,
        Some((PointerButton::Middle, previous))
    );
}

#[test]
fn buffered_pointer_dpi_also_controls_pixel_delta_and_keeps_horizontal_sign() {
    let mut adapter = WinitEventAdapter {
        scale_factor: 3.,
        ..Default::default()
    };
    let actual = translated(
        &mut adapter,
        wheel(
            Some(context(1.5, ModifiersState::empty())),
            MouseScrollDelta::PixelDelta(PhysicalPosition::new(-30., 60.)),
        ),
    );
    assert_eq!(actual.position, Point::new(200., 300.));
    assert_eq!(
        (actual.delta_x, actual.delta_y, actual.wheel_type),
        (-20., 40., WheelType::Pixel)
    );
    let horizontal = translated(
        &mut adapter,
        wheel(
            Some(context(2., ModifiersState::empty())),
            MouseScrollDelta::LineDelta(-0.25, 0.),
        ),
    );
    assert_eq!(horizontal.position, Point::new(150., 225.));
    assert_eq!((horizontal.delta_x, horizontal.delta_y), (-0.25, 0.));
}

#[test]
fn original_and_event_context_wheel_keep_all_sixteen_modifier_combinations() {
    for bits in 0..16 {
        let mut modifiers = ModifiersState::empty();
        modifiers.set(ModifiersState::SHIFT, bits & 1 != 0);
        modifiers.set(ModifiersState::CONTROL, bits & 2 != 0);
        modifiers.set(ModifiersState::ALT, bits & 4 != 0);
        modifiers.set(ModifiersState::SUPER, bits & 8 != 0);
        let mut adapter = WinitEventAdapter {
            modifiers,
            pointer_position: Point::new(200., 300.),
            ..Default::default()
        };
        let original = translated(
            &mut adapter,
            wheel(None, MouseScrollDelta::LineDelta(0., 1.)),
        );
        // 后来的全局状态变化不得覆盖已缓冲滚轮的事件快照。
        adapter.modifiers = ModifiersState::empty();
        let captured = translated(
            &mut adapter,
            wheel(
                Some(context(1.5, modifiers)),
                MouseScrollDelta::LineDelta(0., 1.),
            ),
        );
        assert_eq!(original.modifiers, captured.modifiers);
        assert_eq!(original.position, captured.position);
        assert_eq!(
            (original.delta_x, original.delta_y),
            (captured.delta_x, captured.delta_y)
        );
    }
}

#[test]
fn malformed_explicit_pointer_is_rejected_instead_of_old_position_fallback() {
    let mut adapter = WinitEventAdapter {
        pointer_position: Point::new(10., 20.),
        ..Default::default()
    };
    for scale in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(
            adapter
                .translate(&wheel(
                    Some(context(scale, ModifiersState::empty())),
                    MouseScrollDelta::LineDelta(0., 1.)
                ))
                .is_none()
        );
    }
    let mut malformed = context(1., ModifiersState::empty());
    malformed.position.x = f64::INFINITY;
    assert!(
        adapter
            .translate(&wheel(Some(malformed), MouseScrollDelta::LineDelta(0., 1.)))
            .is_none()
    );
    let ordinary = translated(
        &mut adapter,
        wheel(None, MouseScrollDelta::LineDelta(0., 1.)),
    );
    assert_eq!(
        ordinary.position,
        Point::new(10., 20.),
        "无上下文平台保原行为"
    );
}
