//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::component::Component;
use crate::core::transform::Transform2D;
use crate::core::{BlurEvent, FocusEvent, PointerEvent, Theme};

fn popover(trigger: PopoverTrigger) -> Popover {
    Popover::simple("Inspect", "Transform\nComponents")
        .title("Entity")
        .trigger(trigger)
        .position(20.0, 30.0)
}

#[test]
fn click_popover_opens_closes_and_outside_click_releases() {
    let mut popover = popover(PopoverTrigger::Click);
    popover.update_transform(&Transform2D::translate(100.0, 200.0));
    let mut runtime = crate::core::UiRuntime::new(popover);

    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(132.0, 246.0)));
    assert_eq!(runtime.overlays().len(), 1);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(10.0, 10.0)));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn tab_closes_popover_without_consuming_focus_change() {
    let mut runtime = crate::core::UiRuntime::new(popover(PopoverTrigger::Click));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(32.0, 46.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn hover_popover_opens_and_leave_closes() {
    let mut popover = popover(PopoverTrigger::Hover);
    popover.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut popover,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(Point::new(132.0, 246.0))
        ),
        EventPropagation::Stop
    );
    assert!(popover.is_open());

    assert_eq!(
        Component::handle_event(
            &mut popover,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_leave()
        ),
        EventPropagation::Continue
    );
    assert!(!popover.is_open());
}

#[test]
fn context_menu_popover_opens_from_right_click() {
    let mut popover = popover(PopoverTrigger::ContextMenu);
    popover.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut popover,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Pointer(PointerEvent {
                x: 132.0,
                y: 246.0,
                button: PointerButton::Right,
                event_type: PointerPhase::Click,
                modifiers: Default::default(),
            })
        ),
        EventPropagation::Stop
    );
    assert!(popover.is_open());
}

#[test]
fn focus_popover_uses_target_id() {
    let mut popover = popover(PopoverTrigger::Focus).id("entity-name");

    assert_eq!(
        Component::handle_event(
            &mut popover,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Focus(FocusEvent {
                target_id: "entity-name".to_string(),
            })
        ),
        EventPropagation::Stop
    );
    assert!(popover.is_open());

    assert_eq!(
        Component::handle_event(
            &mut popover,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Blur(BlurEvent {
                target_id: "entity-name".to_string(),
            })
        ),
        EventPropagation::Stop
    );
    assert!(!popover.is_open());
}

#[test]
fn popover_renders_popup_surface_on_an_elevated_layer() {
    let mut popover = popover(PopoverTrigger::Click);
    popover.set_open(true);
    let mut ctx = UIRenderContext::new_headless(420, 220, Theme::light());

    Component::render(&mut popover, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.rect.width >= DEFAULT_POPUP_WIDTH)
    );
    assert!(ctx.has_render_layer(crate::core::RenderLayer::POPOVER));
}

#[test]
fn popconfirm_reports_ok_and_cancel_actions() {
    let mut confirm = Popconfirm::new("Delete", "Delete selected asset?")
        .texts("Delete", "Cancel")
        .position(20.0, 30.0);
    confirm.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut confirm,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(132.0, 246.0))
        ),
        EventPropagation::Stop
    );
    assert!(confirm.is_open());

    let ok = confirm.ok_rect();
    assert_eq!(
        Component::handle_event(
            &mut confirm,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(120.0 + ok.x + 4.0, 230.0 + ok.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(confirm.take_action(), Some(PopconfirmAction::Ok));
    assert!(!confirm.is_open());

    Component::handle_event(
        &mut confirm,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(132.0, 246.0)),
    );
    let cancel = confirm.cancel_rect();
    assert_eq!(
        Component::handle_event(
            &mut confirm,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(120.0 + cancel.x + 4.0, 230.0 + cancel.y + 4.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(confirm.take_action(), Some(PopconfirmAction::Cancel));
}

#[test]
fn popconfirm_outside_click_and_tab_close_without_consuming() {
    let mut confirm = Popconfirm::new("Delete", "Delete selected asset?")
        .texts("Delete", "Cancel")
        .position(20.0, 30.0);
    confirm.update_transform(&Transform2D::translate(100.0, 200.0));
    let mut runtime = crate::core::UiRuntime::new(confirm);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(132.0, 246.0)));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(10.0, 10.0)));
    assert!(runtime.overlays().is_empty());

    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(132.0, 246.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn popconfirm_escape_and_enter_close_with_expected_behavior() {
    let mut runtime =
        crate::core::UiRuntime::new(Popconfirm::new("Delete", "Delete selected asset?"));

    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Enter))
            .consumed
    );
    assert_eq!(runtime.overlays().len(), 1);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());

    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Popconfirm>()
            .unwrap()
            .take_action(),
        Some(PopconfirmAction::Ok)
    );
}

#[test]
fn popconfirm_renders_arrow_and_body_on_an_elevated_layer() {
    let mut confirm = Popconfirm::new("Delete", "Delete selected asset?");
    confirm.set_open(true);
    let mut ctx = UIRenderContext::new_headless(420, 220, Theme::light());

    Component::render(&mut confirm, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|fill| fill.rect.width >= 260.0)
    );
    assert!(ctx.has_render_layer(crate::core::RenderLayer::POPOVER));
}
