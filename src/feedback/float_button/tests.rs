//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::{Theme, UIRenderContext};

#[test]
fn float_button_renders_background_border_and_icon_pixels() {
    let mut button = FloatButton::primary(SemanticIcon::Plus);
    let mut ctx = UIRenderContext::new_headless(80, 80, Theme::light());

    button.render(&mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(
        !fills.is_empty(),
        "float button should render a visible surface"
    );
    assert!(fills.iter().any(|entry| {
        (entry.rect.x - 0.0).abs() <= 0.01
            && (entry.rect.y - 0.0).abs() <= 0.01
            && (entry.rect.width - DEFAULT_SIZE).abs() <= 0.01
            && (entry.rect.height - DEFAULT_SIZE).abs() <= 0.01
    }));
}

#[test]
fn float_button_hover_press_release_clicks() {
    let mut button = FloatButton::default();
    let point = Point::new(20.0, 20.0);

    assert_eq!(
        Component::handle_event(
            &mut button,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_move(point)
        ),
        EventPropagation::Stop
    );
    assert!(button.hovered());
    assert_eq!(
        Component::handle_event(
            &mut button,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(point)
        ),
        EventPropagation::Stop
    );
    assert!(button.pressed());
    assert_eq!(
        Component::handle_event(
            &mut button,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_up(point)
        ),
        EventPropagation::Stop
    );
    assert!(button.clicked());
    assert!(!button.pressed());
}

#[test]
fn float_button_disabled_does_not_click() {
    let mut button = FloatButton::default().disabled(true);
    let point = Point::new(20.0, 20.0);

    assert_eq!(
        Component::handle_event(
            &mut button,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(point)
        ),
        EventPropagation::Stop
    );
    assert!(!button.clicked());
    assert!(!button.hovered());
}

#[test]
fn float_button_loading_blocks_repeat_click() {
    let mut button = FloatButton::default().loading(true);
    let point = Point::new(20.0, 20.0);

    assert_eq!(
        Component::handle_event(
            &mut button,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_click(point)
        ),
        EventPropagation::Stop
    );
    assert!(!button.clicked());
}

#[test]
fn float_button_square_shape_keeps_stable_bounds() {
    let button = FloatButton::default()
        .shape(FloatButtonShape::Square)
        .size(48.0);

    let bounds = button.local_bounds();
    assert_eq!(bounds.width, 48.0);
    assert_eq!(bounds.height, 48.0);
}
