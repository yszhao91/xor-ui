use super::*;
use crate::core::{
    ComponentTransform, FocusRegistration, ImeEvent, KeyboardEvent, LayoutProps, Point,
    PointerButton, PointerEvent, Rect, RenderLayer, TextEvent, Theme, Transform2D,
};
use uuid::Uuid;

#[path = "tests/modal_policy.rs"]
mod modal_policy;

struct RuntimeProbe {
    transform: ComponentTransform,
    layout: LayoutProps,
    primary: ComponentId,
    event_count: usize,
    focus_events: Vec<String>,
}

impl RuntimeProbe {
    fn new(primary: ComponentId) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout: LayoutProps::new(),
            primary,
            event_count: 0,
            focus_events: Vec::new(),
        }
    }
}

fn keyboard(key: KeyCode, shift: bool) -> UiEvent {
    UiEvent::Keyboard(KeyboardEvent {
        key,
        event_type: KeyboardEventType::Down,
        ctrl: false,
        shift,
        alt: false,
        meta: false,
        repeat: false,
    })
}

#[test]
fn runtime_dispatches_a_logical_event_once_and_applies_capture() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));

    let outcome = runtime.dispatch_event(&UiEvent::Text(TextEvent::new("capture")));
    assert!(outcome.consumed);
    assert!(outcome.redraw_requested);
    assert_eq!(outcome.focused, Some(id));
    assert_eq!(outcome.pointer_capture, Some(id));

    let probe = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<RuntimeProbe>()
        .expect("runtime probe");
    assert_eq!(probe.event_count, 1);
    assert_eq!(probe.focus_events, vec![format!("focus:{id}")]);
}

#[test]
fn tab_navigation_is_unique_and_respects_shift() {
    let first_input = crate::data_entry::Input::default();
    let second_input = crate::data_entry::Input::default();
    let first = first_input.id();
    let second = second_input.id();
    let mut group = crate::data_entry::InputGroup::new();
    group.add_input(first_input);
    group.add_input(second_input);
    let mut runtime = UiRuntime::new(group);

    assert_eq!(
        runtime
            .dispatch_event(&keyboard(KeyCode::Tab, false))
            .focused,
        Some(first)
    );
    assert_eq!(
        runtime
            .dispatch_event(&keyboard(KeyCode::Tab, false))
            .focused,
        Some(second)
    );
    assert_eq!(
        runtime
            .dispatch_event(&keyboard(KeyCode::Tab, true))
            .focused,
        Some(first)
    );
}

#[test]
fn modal_overlay_closes_from_outside_click_and_restores_focus() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));

    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("overlay")));
    assert_eq!(runtime.overlays().len(), 1);
    assert_eq!(runtime.focused(), Some(id));
    let overlay_id = runtime.overlays()[0].id;

    let outside = UiEvent::Pointer(PointerEvent {
        x: 90.0,
        y: 90.0,
        button: PointerButton::Left,
        event_type: PointerPhase::Down,
        modifiers: Default::default(),
    });
    let outcome = runtime.dispatch_event(&outside);
    assert_eq!(outcome.closed_overlays, vec![overlay_id]);
    assert!(runtime.overlays().is_empty());
    let probe = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<RuntimeProbe>()
        .expect("runtime probe");
    assert_eq!(
        probe.event_count, 1,
        "关闭覆盖层的同一次按下不能继续穿透到底层根组件"
    );
}

#[test]
fn ime_composition_suppresses_shortcuts_and_overlay_policies() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("overlay")));

    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Preedit("ni".into(), Some(2))));
    let outcome = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(outcome.consumed);
    assert!(outcome.closed_overlays.is_empty());

    runtime.dispatch_event(&UiEvent::Ime(ImeEvent::Commit("你".into())));
    let outcome = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(outcome.consumed);
    assert_eq!(outcome.closed_overlays.len(), 1);
}

#[test]
fn window_focus_loss_clears_focus_capture_and_ime_area() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("capture")));

    let outcome = runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert_eq!(outcome.focused, None);
    assert_eq!(outcome.pointer_capture, None);
    assert_eq!(outcome.ime_candidate_area, None);
}

#[test]
fn pointer_down_on_non_focusable_content_blurs_input_and_closes_ime_session() {
    let input = crate::data_entry::Input::default();
    let input_id = input.id();
    let mut runtime = UiRuntime::new(input);

    let focused = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(8.0, 8.0)));
    assert_eq!(focused.focused, Some(input_id));
    assert!(focused.ime_candidate_area.is_some());

    let blurred = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(500.0, 500.0)));
    assert_eq!(blurred.focused, None);
    assert_eq!(blurred.ime_candidate_area, None);
}

#[test]
fn popover_opened_inside_modal_inherits_modal_stacking_context() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("overlay")));
    let modal_z = runtime.overlays()[0].z_index;

    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("popover")));
    assert_eq!(runtime.overlays().len(), 2);
    assert_eq!(
        runtime.overlays()[1].z_index,
        modal_z + RenderLayer::POPOVER.z_index()
    );
    assert!(runtime.overlays()[1].z_index > runtime.overlays()[0].z_index);
}

#[test]
fn non_blocking_overlay_cannot_bypass_modal_input_barrier() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    let mut modal = OverlaySpec::new(id, Rect::new(10.0, 10.0, 40.0, 40.0)).modal(vec![id]);
    modal.close_on_outside_click = false;
    let modal_id = modal.id;
    let mut tooltip = OverlaySpec::new(id, Rect::new(20.0, 20.0, 20.0, 20.0));
    tooltip.z_index = RenderLayer::TOOLTIP.z_index();
    tooltip.blocks_input_below = false;
    let tooltip_id = tooltip.id;
    runtime.overlays.push(modal);
    runtime.overlays.push(tooltip);

    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(90.0, 90.0)));

    assert!(outcome.consumed);
    assert_eq!(outcome.closed_overlays, vec![tooltip_id]);
    assert_eq!(runtime.overlays().len(), 1);
    assert_eq!(runtime.overlays()[0].id, modal_id);
    let probe = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<RuntimeProbe>()
        .expect("runtime probe");
    assert_eq!(probe.event_count, 0);
}

#[test]
fn window_focus_loss_closes_non_modal_overlays_but_keeps_modal_forms() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    runtime
        .overlays
        .push(OverlaySpec::new(id, Rect::new(10.0, 10.0, 20.0, 20.0)));
    runtime
        .overlays
        .push(OverlaySpec::new(id, Rect::new(20.0, 20.0, 20.0, 20.0)).modal(vec![id]));
    let menu_id = runtime.overlays[0].id;
    let modal_id = runtime.overlays[1].id;

    let outcome = runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert_eq!(outcome.closed_overlays, vec![menu_id]);
    assert_eq!(
        runtime
            .overlays()
            .iter()
            .map(|overlay| overlay.id)
            .collect::<Vec<_>>(),
        vec![modal_id]
    );
}

#[test]
fn runtime_tracks_logical_scale_factor_and_animation_time() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::ScaleFactorChanged {
        scale_factor: 2.0,
    }));
    assert_eq!(runtime.scale_factor(), 2.0);

    let now = runtime.last_tick + Duration::from_millis(16);
    let outcome = runtime.tick(now);
    assert_eq!(runtime.delta(), Duration::from_millis(16));
    assert!(outcome.redraw_requested);

    let mut ctx = UIRenderContext::new_headless(100, 100, Theme::light());
    runtime.render(&mut ctx);
    let stable_outcome = runtime.tick(now + Duration::from_millis(16));
    assert!(
        !stable_outcome.redraw_requested,
        "仅推进时钟不能让稳定界面持续重绘"
    );
    let _ = Transform2D::identity();
}

#[test]
fn blocking_overlay_consumes_pointer_down_inside_without_reaching_underlying_component() {
    let id = Uuid::new_v4();
    let mut runtime = UiRuntime::new(RuntimeProbe::new(id));

    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("overlay")));
    assert_eq!(runtime.overlays().len(), 1);

    let outcome = runtime.dispatch_event(&UiEvent::pointer_down(Point::new(20.0, 20.0)));
    assert!(
        outcome.consumed,
        "阻挡型遮罩命中内部时应拦截点击，避免透传到底层组件"
    );

    let probe = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<RuntimeProbe>()
        .expect("runtime probe");
    assert_eq!(
        probe.event_count, 1,
        "点击遮罩内部不应触发底层 Pointer Down"
    );
}

#[path = "tests/component_contract.rs"]
mod component_contract;
