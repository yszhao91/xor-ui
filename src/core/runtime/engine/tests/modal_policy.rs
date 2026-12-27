//! 覆盖层的键盘、指针和焦点必须遵循同一个层级。
use super::*;

#[test]
fn focus_and_blur_outputs_are_delivered_once_to_the_host() {
    let mut runtime = UiRuntime::new(RuntimeProbe::new(Uuid::new_v4()));
    let focus = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(
        focus.application_actions,
        [ApplicationAction::new("probe.focus")]
    );
    assert!(runtime.synchronize().application_actions.is_empty());
    let blur = runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert_eq!(
        blur.clipboard_commands,
        [ClipboardCommand::Write("probe.blur".into())]
    );
    assert!(runtime.synchronize().clipboard_commands.is_empty());
}

#[test]
fn hidden_composition_does_not_swallow_the_next_tab() {
    let mut runtime = UiRuntime::new(crate::Input::default());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit("ni".into(), Some(2))));
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<crate::Input>()
        .unwrap()
        .config
        .disabled = true;
    let outcome = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(!runtime.ime.is_composing());
    assert!(outcome.ime_candidate_area.is_none());
    assert!(outcome.focused.is_none());
}

#[test]
fn modal_tab_and_escape_do_not_close_an_underlying_overlay() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    let bounds = Rect::new(10., 10., 100., 100.);
    let mut modal = OverlaySpec::new(id, bounds).modal(vec![id]);
    modal.close_on_tab = false;
    modal.close_on_escape = false;
    runtime.overlays = vec![OverlaySpec::new(id, bounds), modal];
    for key in [KeyCode::Tab, KeyCode::Escape] {
        let result = runtime.dispatch_event(&UiEvent::key_down(key));
        assert!(result.closed_overlays.is_empty());
        assert_eq!(runtime.overlays().len(), 2);
    }
}

#[test]
fn escape_uses_visual_z_order_even_if_a_lower_overlay_mounted_last() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    let mut high = OverlaySpec::new(id, Rect::new(5., 5., 12., 12.));
    high.z_index += 2;
    let high_id = high.id;
    runtime.overlays = vec![high, OverlaySpec::new(id, Rect::new(1., 1., 8., 8.))];
    let result = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert_eq!(result.closed_overlays, vec![high_id]);
}

#[test]
fn captured_top_overlay_does_not_close_the_modal_behind_it() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("capture")));
    let base = OverlaySpec::new(Uuid::new_v4(), Rect::new(1., 1., 8., 8.)).modal(vec![id]);
    let mut top = OverlaySpec::new(id, Rect::new(20., 20., 50., 50.));
    top.z_index = base.z_index + 1;
    runtime.overlays = vec![base, top];
    let result = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(35., 35.)));
    assert!(result.closed_overlays.is_empty());
    assert_eq!(runtime.overlays().len(), 2);
    assert_eq!(runtime.pointer_capture(), Some(id));
}

#[test]
fn native_surface_delivers_lifecycle_effects_without_replaying_them() {
    let id = Uuid::new_v4();
    let mut rt = UiRuntime::new(RuntimeProbe::new(id));
    let focus = rt.synchronize_native_focus(id, true);
    assert_eq!(
        focus.application_actions,
        [ApplicationAction::new("probe.focus")]
    );
    assert!(
        rt.synchronize_native_focus(id, true)
            .application_actions
            .is_empty()
    );
    assert!(
        rt.synchronize_native_focus(Uuid::new_v4(), false)
            .clipboard_commands
            .is_empty()
    );
    let blur = rt.synchronize_native_focus(id, false);
    assert_eq!(
        blur.clipboard_commands,
        [ClipboardCommand::Write("probe.blur".into())]
    );
    assert!(rt.synchronize().clipboard_commands.is_empty());
}
