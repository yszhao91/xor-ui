//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;

#[test]
fn slider_component_event_updates_value_from_world_coordinates() {
    let mut slider = Slider::new(0.0).position(40.0, 20.0);
    slider.update_transform(&Transform2D::identity());

    assert_eq!(
        Component::handle_event(
            &mut slider,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_down(Point::new(190.0, 40.0))
        ),
        EventPropagation::Stop
    );
    assert!(slider.get_value() > 45.0 && slider.get_value() < 55.0);

    assert_eq!(
        Component::handle_event(
            &mut slider,
            &mut crate::core::EventCtx::default(),
            &UiEvent::pointer_up(Point::new(190.0, 40.0))
        ),
        EventPropagation::Stop
    );
}

#[test]
fn slider_public_render_delegates_to_component_path() {
    let mut ctx = UIRenderContext::new_headless(380, 120, Theme::light());
    let mut slider = Slider::new(35.0).position(40.0, 20.0);

    slider.render(&mut ctx);

    assert!(
        !ctx.shape_renderer.vertices.is_empty(),
        "public render should draw through the unified component path"
    );
}
