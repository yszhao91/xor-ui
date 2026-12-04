//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{KeyCode, Theme, UIRenderContext, UiRuntime};

fn runtime_drawer(runtime: &mut UiRuntime) -> &mut Drawer {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<Drawer>()
        .expect("drawer runtime root")
}

#[test]
fn drawer_renders_mask_panel_header_and_body_backgrounds() {
    let mut drawer = Drawer::new(
        DrawerConfig::new("Inspector")
            .visible(true)
            .placement(DrawerPlacement::Right)
            .content("Selected entity"),
    )
    .size(800.0, 600.0);
    let mut ctx = UIRenderContext::new_headless(820, 620, Theme::light());

    drawer.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 4,
        "drawer should render mask, panel, header and divider/background fills: {fills:?}"
    );
    assert!(fills.iter().any(|entry| {
        (entry.rect.x - 0.0).abs() <= 0.01
            && (entry.rect.y - 0.0).abs() <= 0.01
            && (entry.rect.width - 800.0).abs() <= 0.01
            && (entry.rect.height - 600.0).abs() <= 0.01
    }));
    assert!(ctx.has_render_layer(RenderLayer::MODAL));
    assert!(drawer.panel_rect.is_some());
    assert!(drawer.close_rect.is_some());
}

#[test]
fn drawer_mask_click_closes_without_panel_click_closing() {
    let drawer = Drawer::new(
        DrawerConfig::new("Inspector")
            .visible(true)
            .placement(DrawerPlacement::Right),
    )
    .size(800.0, 600.0);
    let mut runtime = UiRuntime::new(drawer);

    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(620.0, 90.0)))
            .consumed
    );
    assert!(runtime_drawer(&mut runtime).visible());

    assert!(
        runtime
            .dispatch_event(&UiEvent::pointer_down(Point::new(120.0, 90.0)))
            .consumed
    );
    let drawer = runtime_drawer(&mut runtime);
    assert!(!drawer.visible());
    assert_eq!(drawer.last_action, DrawerAction::Close);
}

#[test]
fn drawer_escape_closes_when_keyboard_enabled() {
    let drawer = Drawer::new(DrawerConfig::new("Settings").visible(true)).keyboard(true);
    let mut runtime = UiRuntime::new(drawer);

    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .consumed
    );
    assert!(!runtime_drawer(&mut runtime).visible());
}

#[test]
fn drawer_keyboard_event_respects_disabled_keyboard_closing() {
    let drawer = Drawer::new(DrawerConfig::new("Settings").visible(true)).keyboard(false);
    let mut runtime = UiRuntime::new(drawer);

    assert!(
        !runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Escape))
            .consumed
    );
    assert!(runtime_drawer(&mut runtime).visible());
}

#[test]
fn drawer_close_button_uses_hover_press_release_flow() {
    let mut drawer = Drawer::new(DrawerConfig::new("Inspector").visible(true))
        .placement(DrawerPlacement::Right)
        .size(800.0, 600.0);
    drawer.update_cached_rects();
    let close = drawer.close_rect.unwrap();
    let point = Point::new(close.x + close.width / 2.0, close.y + close.height / 2.0);

    assert_eq!(
        Component::handle_event(
            &mut drawer,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(point)
        ),
        EventPropagation::Stop
    );
    assert!(drawer.close_hovered());
    assert_eq!(
        Component::handle_event(
            &mut drawer,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut drawer,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_up(point)
        ),
        EventPropagation::Stop
    );
    assert!(!drawer.visible());
}
