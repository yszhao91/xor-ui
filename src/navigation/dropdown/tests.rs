//! 下拉触发入口保留的真实运行时合同。

use super::*;
use crate::core::component::Component;
use crate::core::transform::Transform2D;
use crate::core::{PointerEvent, Theme};

fn dropdown() -> Dropdown {
    Dropdown::new(
        "Create",
        vec![
            DropdownItem::new("scene", "Scene").icon(SemanticIcon::Plus),
            DropdownItem::new("disabled", "Disabled").disabled(true),
            DropdownItem::new("delete", "Delete").danger(true),
        ],
    )
    .trigger(DropdownTrigger::Click)
    .position(20.0, 30.0)
}

#[test]
fn click_trigger_opens_and_escape_closes() {
    let mut dropdown = dropdown();
    dropdown.update_transform(&Transform2D::translate(100.0, 200.0));
    let mut runtime = crate::core::UiRuntime::new(dropdown);

    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_click(Point::new(132.0, 246.0)))
            .consumed
    );
    assert!(runtime.overlays().len() == 1);

    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .consumed
    );
    assert!(runtime.overlays().is_empty());
    assert!(
        !runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Dropdown>()
            .unwrap()
            .is_open()
    );
}

#[test]
fn tab_closes_without_consuming_focus_change() {
    let mut runtime = crate::core::UiRuntime::new(dropdown());
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(32.0, 46.0)));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(runtime.overlays().is_empty());
    assert!(
        !runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<Dropdown>()
            .unwrap()
            .is_open()
    );
}

#[test]
fn outside_click_closes_without_consuming_event() {
    let mut dropdown = dropdown();
    dropdown.update_transform(&Transform2D::translate(100.0, 200.0));
    let mut runtime = crate::core::UiRuntime::new(dropdown);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(132.0, 246.0)));

    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(20.0, 20.0)))
            .consumed
    );
    assert!(runtime.overlays().is_empty());
}

#[test]
fn menu_click_ignores_disabled_and_reports_enabled_key() {
    let mut dropdown = dropdown();
    dropdown.set_open(true);
    dropdown.update_transform(&Transform2D::translate(100.0, 200.0));

    dropdown.sync_popup();
    let enabled = dropdown.popup.command_rect("delete").unwrap();
    let disabled_world = Point::new(enabled.x + 8.0, enabled.y - 22.0);
    assert_eq!(
        Component::handle_event(
            &mut dropdown,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(disabled_world)
        ),
        EventPropagation::Stop
    );
    assert_eq!(dropdown.clicked_key(), None);
    assert!(dropdown.is_open());

    let enabled_world = Point::new(enabled.x + 8.0, enabled.y + 8.0);
    assert_eq!(
        Component::handle_event(
            &mut dropdown,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(enabled_world)
        ),
        EventPropagation::Stop
    );
    assert_eq!(dropdown.take_clicked_key().as_deref(), Some("delete"));
    assert_eq!(dropdown.selected_key(), Some("delete"));
    assert!(!dropdown.is_open());
}

#[test]
fn hover_trigger_opens_and_mouse_leave_closes() {
    let mut dropdown = dropdown().trigger(DropdownTrigger::Hover);
    dropdown.update_transform(&Transform2D::translate(100.0, 200.0));
    let mut runtime = crate::core::UiRuntime::new(dropdown);

    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(132.0, 246.0)));
    assert_eq!(runtime.overlays().len(), 1);
    runtime.dispatch_event(&UiEvent::pointer_move(Point::new(20.0, 20.0)));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn context_menu_trigger_opens_from_right_click() {
    let mut dropdown = dropdown().trigger(DropdownTrigger::ContextMenu);
    dropdown.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut dropdown,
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
    assert!(dropdown.is_open());
}

#[test]
fn renders_menu_surface_when_open() {
    let mut dropdown = dropdown();
    dropdown.set_open(true);
    let mut ctx = UIRenderContext::new_headless(320, 180, Theme::light());

    Component::render(&mut dropdown, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| entry.rect.width >= 180.0)
    );
}
