//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

#[test]
fn notification_renders_card_background_icon_and_description_surface() {
    let mut notification =
        Notification::success("Scene saved").description("SampleScene saved to disk");
    let mut ctx = UIRenderContext::new_headless(420, 160, Theme::light());

    notification.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        fills.len() >= 2,
        "notification should render card background and description divider: {fills:?}"
    );
    assert!(fills.iter().any(|entry| {
        (entry.rect.x - 0.0).abs() <= 0.01
            && (entry.rect.y - 0.0).abs() <= 0.01
            && (entry.rect.width - DEFAULT_WIDTH).abs() <= 0.01
            && (entry.rect.height - 112.0).abs() <= 0.01
    }));
    assert!(notification.close_rect.is_some());
}

#[test]
fn notification_close_button_uses_press_release_flow() {
    let mut notification = Notification::info("Build complete");
    notification.render(&mut UIRenderContext::new_headless(420, 120, Theme::light()));
    let close = notification.close_rect.unwrap();
    let point = Point::new(close.x + close.width / 2.0, close.y + close.height / 2.0);

    assert_eq!(
        Component::handle_event(
            &mut notification,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(point)
        ),
        EventPropagation::Stop
    );
    assert!(notification.close_hovered());
    assert_eq!(
        Component::handle_event(
            &mut notification,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(point)
        ),
        EventPropagation::Stop
    );
    assert_eq!(
        Component::handle_event(
            &mut notification,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_up(point)
        ),
        EventPropagation::Stop
    );
    assert!(!notification.visible());
    assert_eq!(notification.last_action, NotificationAction::Close);
}

#[test]
fn notification_outside_click_does_not_consume_or_close() {
    let mut notification = Notification::warning("Asset missing");

    assert_eq!(
        Component::handle_event(
            &mut notification,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(Point::new(500.0, 140.0))
        ),
        EventPropagation::Continue
    );
    assert!(notification.visible());
}

#[test]
fn notification_placement_anchor_uses_card_bounds() {
    let notification = Notification::error("Compile failed")
        .description("See console")
        .width(320.0);
    let position = notification.anchor_position(800.0, 600.0, 24.0);

    assert_eq!(position.x, 456.0);
    assert_eq!(position.y, 24.0);
}
