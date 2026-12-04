//! 提示框已有事件、焦点与绘制回归合同。
use super::*;
use crate::core::component::Component;
use crate::core::transform::Transform2D;
use crate::core::{BlurEvent, PointerEvent, Theme};

fn tooltip(trigger: TooltipTrigger) -> Tooltip {
    Tooltip::new("Move", "Move selected object")
        .trigger(trigger)
        .position(20.0, 30.0)
}

#[test]
fn hover_trigger_opens_and_outside_move_closes() {
    let mut tooltip = tooltip(TooltipTrigger::Hover);
    tooltip.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut tooltip,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(Point::new(132.0, 246.0))
        ),
        EventPropagation::Stop
    );
    assert!(tooltip.is_open());

    assert_eq!(
        Component::handle_event(
            &mut tooltip,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(Point::new(8.0, 8.0))
        ),
        EventPropagation::Continue
    );
    assert!(!tooltip.is_open());
}

#[test]
fn click_trigger_toggles_and_outside_click_closes() {
    let mut tooltip = tooltip(TooltipTrigger::Click);
    tooltip.update_transform(&Transform2D::translate(100.0, 200.0));
    let mut runtime = crate::core::UiRuntime::new(tooltip);

    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(132.0, 246.0)));
    assert_eq!(runtime.overlays().len(), 1);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(8.0, 8.0)));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn context_menu_trigger_opens_from_right_click() {
    let mut tooltip = tooltip(TooltipTrigger::ContextMenu);
    tooltip.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut tooltip,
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
    assert!(tooltip.is_open());
}

#[test]
fn escape_closes_open_tooltip() {
    let mut runtime = crate::core::UiRuntime::new(tooltip(TooltipTrigger::Click));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .consumed
    );
    assert!(runtime.overlays().is_empty());
}

#[test]
fn tab_closes_open_tooltip_without_consuming_focus_change() {
    let mut runtime = crate::core::UiRuntime::new(tooltip(TooltipTrigger::Click));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(10.0, 10.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn focus_trigger_respects_configured_id() {
    let mut tooltip = tooltip(TooltipTrigger::Focus).id("tool-move");

    assert_eq!(
        Component::handle_event(
            &mut tooltip,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Focus(FocusEvent {
                target_id: "other".to_string(),
            })
        ),
        EventPropagation::Continue
    );
    assert!(!tooltip.is_open());

    assert_eq!(
        Component::handle_event(
            &mut tooltip,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Focus(FocusEvent {
                target_id: "tool-move".to_string(),
            })
        ),
        EventPropagation::Stop
    );
    assert!(tooltip.is_open());

    assert_eq!(
        Component::handle_event(
            &mut tooltip,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Blur(BlurEvent {
                target_id: "tool-move".to_string(),
            })
        ),
        EventPropagation::Stop
    );
    assert!(!tooltip.is_open());
}

#[test]
fn renders_popup_surface_when_open() {
    let mut tooltip = tooltip(TooltipTrigger::Click);
    tooltip.set_open(true);
    let mut ctx = UIRenderContext::new_headless(320, 180, Theme::light());

    Component::render(&mut tooltip, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| entry.rect.height == TOOLTIP_HEIGHT)
    );
}

#[test]
fn popup_only_renders_without_trigger_surface() {
    let mut tooltip = tooltip(TooltipTrigger::Hover).popup_only();
    tooltip.set_open(true);
    let mut ctx = UIRenderContext::new_headless(320, 180, Theme::light());

    Component::render(&mut tooltip, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills
            .iter()
            .any(|entry| entry.rect.height == TOOLTIP_HEIGHT)
    );
    assert!(
        !fills
            .iter()
            .any(|entry| entry.rect.width == DEFAULT_TRIGGER_WIDTH
                && entry.rect.height == DEFAULT_TRIGGER_HEIGHT),
        "popup-only tooltip should not draw its trigger surface"
    );
}
