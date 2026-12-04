use super::*;
use crate::core::component::Component;
use crate::core::transform::Transform2D;
use crate::core::{PointerEvent, Theme};

fn menu() -> ContextMenu {
    ContextMenu::new(vec![
        ContextMenuItem::new("rename", "Rename")
            .icon(SemanticIcon::Edit)
            .shortcut("F2"),
        ContextMenuItem::new("create", "Create").children(vec![
            ContextMenuItem::new("folder", "Folder"),
            ContextMenuItem::new("script", "Script").disabled(true),
        ]),
        ContextMenuItem::separator(),
        ContextMenuItem::new("delete", "Delete").danger(true),
    ])
    .position(20.0, 30.0)
}

#[test]
fn context_menu_opens_from_right_click_in_world_coordinates() {
    let mut menu = menu();
    menu.update_transform(&Transform2D::translate(100.0, 200.0));

    assert_eq!(
        Component::handle_event(
            &mut menu,
            &mut crate::core::EventCtx::default(),
            &UiEvent::Pointer(PointerEvent {
                x: 220.0,
                y: 280.0,
                button: PointerButton::Right,
                event_type: PointerPhase::Click,
                modifiers: Default::default(),
            })
        ),
        EventPropagation::Stop
    );
    assert!(menu.is_open());

    assert_eq!(
        Component::handle_event(
            &mut menu,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(232.0, 292.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(menu.take_clicked_key().as_deref(), Some("rename"));
}

#[test]
fn context_menu_submenu_and_disabled_items_are_stateful() {
    let mut menu = menu();
    menu.open_at(Point::new(40.0, 50.0));

    assert_eq!(
        Component::handle_event(
            &mut menu,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(Point::new(54.0, 91.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(menu.hovered_key(), Some("create"));

    assert_eq!(
        Component::handle_event(
            &mut menu,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(244.0, 91.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(menu.take_clicked_key().as_deref(), Some("create/folder"));

    menu.open_at(Point::new(40.0, 50.0));
    Component::handle_event(
        &mut menu,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_move(Point::new(54.0, 91.0)),
    );
    assert_eq!(
        Component::handle_event(
            &mut menu,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(244.0, 119.0))
        ),
        EventPropagation::Stop
    );
    assert_eq!(menu.clicked_key(), None);
    assert!(menu.is_open());
}

#[test]
fn context_menu_closes_from_escape_tab_and_outside_click() {
    let open_runtime = || {
        let mut runtime = crate::core::UiRuntime::new(menu());
        runtime.dispatch_event(&UiEvent::Pointer(PointerEvent {
            x: 40.0,
            y: 50.0,
            button: PointerButton::Right,
            event_type: PointerPhase::Down,
            modifiers: Default::default(),
        }));
        runtime
    };

    let mut runtime = open_runtime();
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert!(runtime.overlays().is_empty());

    let mut runtime = open_runtime();
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(runtime.overlays().is_empty());

    let mut runtime = open_runtime();
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(4.0, 4.0)));
    assert!(runtime.overlays().is_empty());
}

#[test]
fn context_menu_renders_elevated_popup_surface() {
    let mut menu = menu();
    menu.open_at(Point::new(40.0, 50.0));
    let mut ctx = UIRenderContext::new_headless(360, 220, Theme::light());

    Component::render(&mut menu, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| (entry.rect.width - 196.0).abs() <= 0.01)
    );
    assert!(ctx.has_render_layer(RenderLayer::POPOVER));
}
