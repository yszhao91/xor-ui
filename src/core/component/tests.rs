//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;

#[test]
fn component_transform_converts_event_points_to_local_space() {
    let mut transform = ComponentTransform::at(20.0, 30.0);
    transform.update_world_transform(&Transform2D::translate(100.0, 200.0));

    let local = transform
        .event_point_to_local(&UiEvent::pointer_click(Point::new(132.0, 246.0)))
        .expect("expected local pointer position");
    assert!((local.x - 12.0).abs() <= 0.001);
    assert!((local.y - 16.0).abs() <= 0.001);
    assert!(
        transform
            .event_point_to_local(&UiEvent::key_down(crate::core::KeyCode::Enter))
            .is_none()
    );
}

#[test]
fn component_transform_recomputes_when_only_parent_moves() {
    let mut transform = ComponentTransform::at(20.0, 30.0);
    assert!(transform.update_world_transform(&Transform2D::translate(100.0, 200.0)));
    assert!(!transform.dirty);

    assert!(transform.update_world_transform(&Transform2D::translate(300.0, 400.0)));
    assert_eq!(transform.local_to_world(0.0, 0.0), (320.0, 430.0));
    assert!(!transform.update_world_transform(&Transform2D::translate(300.0, 400.0)));
}
