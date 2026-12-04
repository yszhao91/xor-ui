//! 自由颜色、实际输入焦点、窗口边界和拖动生命周期验收。
use super::*;
#[test]
fn free_color_inputs_reject_invalid_hex_and_rgba_and_cancel_restores_original() {
    let mut picker = picker().open(true);
    let original = picker.value();
    let mut ctx = EventCtx::default();
    picker.fields[0].set_value("#12zz00");
    picker.accept_field(0, &mut ctx);
    assert_eq!(picker.value(), original);
    picker.finish(&mut ctx, true);
    assert!(picker.is_open);
    assert!(picker.take_result().is_none());
    picker.fields[0].set_value("#3366CC80");
    picker.accept_field(0, &mut ctx);
    assert_eq!(picker.value(), [0.2, 0.4, 0.8, 128.0 / 255.0]);
    picker.fields[1].set_value("999");
    picker.accept_field(1, &mut ctx);
    assert_eq!(picker.value()[0], 0.2);
    picker.finish(&mut ctx, false);
    assert_eq!(picker.take_result(), Some(ColorPickerResult::Cancelled));
    assert_eq!(picker.value(), original);
    assert!(color_math::parse_hex("中文颜色").is_none());
}
#[test]
fn hue_survives_black_and_spectrum_alpha_uses_shared_hit_geometry() {
    let mut p = ColorPicker::color([0.0, 0.0, 0.0, 1.0]).open(true);
    let mut ctx = EventCtx::default();
    let r = p.spectrum_rect(ColorPickerTarget::Hue);
    p.update_spectrum(
        ColorPickerTarget::Hue,
        Point::new(r.x + r.width * 0.6, r.y),
        &mut ctx,
    );
    let r = p.spectrum_rect(ColorPickerTarget::SaturationValue);
    p.update_spectrum(
        ColorPickerTarget::SaturationValue,
        Point::new(r.right(), r.y),
        &mut ctx,
    );
    assert!((color_math::hsv(p.value())[0] - 0.6).abs() < 0.001);
    let r = p.spectrum_rect(ColorPickerTarget::Alpha);
    p.update_spectrum(
        ColorPickerTarget::Alpha,
        Point::new(r.x + r.width * 0.25, r.y),
        &mut ctx,
    );
    assert_eq!(p.value()[3], 0.25);
}

#[test]
fn compact_popup_keeps_hex_rgba_confirm_and_visible_presets_inside_window() {
    for (w, h) in [
        (200.0, 300.0),
        (360.0, 360.0),
        (640.0, 480.0),
        (1000.0, 800.0),
    ] {
        let mut p = picker().position(w - 160.0, h - 50.0).open(true);
        p.set_popup_viewport(w, h);
        p.update_transform(&Transform2D::identity());
        let popup = p.popup_world_rect();
        assert!(popup.x >= 0.0 && popup.y >= 0.0 && popup.right() <= w && popup.bottom() <= h);
        for i in 0..5 {
            let rect = p.transform.local_rect_to_world(p.field_rect(i));
            assert!(
                popup.contains(Point::new(rect.x, rect.y))
                    && popup.contains(Point::new(rect.right(), rect.bottom()))
            );
        }
        for i in 0..p.visible_preset_count() {
            let r = p.swatch_rect(i);
            assert!(r.right() <= p.popup_bounds().right());
            assert!(r.bottom() < p.button_rect(true).y);
        }
    }
}

#[test]
fn tab_focused_hex_supports_real_text_entry_and_enter_confirmation() {
    let mut runtime = crate::UiRuntime::new(picker());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(8.0, 8.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    let p = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<ColorPicker>()
        .unwrap();
    let hex_id = p.fields[0].id();
    assert!(p.fields[0].focused);
    assert_eq!(runtime.focused(), Some(hex_id));
    let mut all = crate::KeyboardEvent::new(KeyCode::A, crate::KeyboardEventType::Down);
    all.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(all));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent {
        text: "#11223344".into(),
    }));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(runtime.overlays().is_empty());
    let p = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<ColorPicker>()
        .unwrap();
    assert_eq!(
        p.take_result(),
        Some(ColorPickerResult::Accepted([
            17.0 / 255.0,
            34.0 / 255.0,
            51.0 / 255.0,
            68.0 / 255.0
        ]))
    );
}

#[test]
fn color_real_runtime_drag_uses_modal_owner_and_releases_on_cancel() {
    let mut runtime = crate::UiRuntime::new(picker().open(true));
    let p = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<ColorPicker>()
        .unwrap();
    let original = p.value();
    let r = p.spectrum_rect(ColorPickerTarget::SaturationValue);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(r.x + 20.0, r.y + 10.0)));
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(r.x + 150.0, r.y + 80.0)));
    runtime.dispatch_event(&UiEvent::pointer_up(Point::new(r.x + 150.0, r.y + 80.0)));
    let p = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<ColorPicker>()
        .unwrap();
    assert_ne!(p.value(), original);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.pointer_capture().is_none());
    assert!(runtime.overlays().is_empty());
    let p = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<ColorPicker>()
        .unwrap();
    assert_eq!(p.value(), original);
}
