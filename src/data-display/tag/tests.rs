//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

#[test]
fn tag_position_and_size_builders_update_component_state() {
    let tag = Tag::with_text("env").position(40.0, 50.0).size(120.0, 32.0);

    assert_eq!(tag.transform.local_transform.m13, 40.0);
    assert_eq!(tag.transform.local_transform.m23, 50.0);
    assert_eq!(tag.size, (120.0, 32.0));
    assert_eq!(tag.get_actual_width(), 120.0);
    assert_eq!(tag.get_actual_height(), 32.0);
}

#[test]
fn closable_tag_uses_world_coordinates_and_ignores_outside_clicks() {
    let mut tag = Tag::new(TagConfig::new("env").closable(true))
        .position(40.0, 50.0)
        .size(120.0, 32.0);
    tag.update_transform(&Transform2D::translate(100.0, 200.0));

    let outside = Component::handle_event(
        &mut tag,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(120.0, 220.0)),
    );
    assert_eq!(outside, EventPropagation::Continue);
    assert!(tag.is_visible());

    let close = Component::handle_event(
        &mut tag,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(190.0, 266.0)),
    );
    assert_eq!(close, EventPropagation::Stop);
    assert!(!tag.is_visible());
}

#[test]
fn checkable_tag_toggles_from_world_coordinates() {
    let mut tag = CheckableTag::with_text("all");
    tag.transform_mut().set_position(10.0, 20.0);
    tag.update_transform(&Transform2D::translate(100.0, 200.0));

    let result = Component::handle_event(
        &mut tag,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(125.0, 235.0)),
    );

    assert_eq!(result, EventPropagation::Stop);
    assert!(tag.is_checked());
}
