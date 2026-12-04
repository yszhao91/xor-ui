//! 原模块的测试/示例所有权保持；单独编译源承载原用例。
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

#[test]
fn action_segment_group_clicks_from_world_coordinates() {
    let mut group = ActionSegmentGroup::new(vec![
        ActionSegment::new("move", "Move", 80.0),
        ActionSegment::new("rotate", "Rotate", 90.0),
    ])
    .gap(8.0)
    .position(20.0, 30.0);
    group.update_transform(&Transform2D::translate(100.0, 200.0));

    let result = Component::handle_event(
        &mut group,
        &mut crate::core::EventCtx::default(),
        &UiEvent::pointer_click(Point::new(215.0, 245.0)),
    );

    assert_eq!(result, EventPropagation::Stop);
    assert_eq!(group.clicked_key(), Some("rotate"));
    assert_eq!(group.take_clicked_key().as_deref(), Some("rotate"));
    assert_eq!(group.clicked_key(), None);
}

#[test]
fn action_segment_group_renders_segment_rects() {
    let mut group = ActionSegmentGroup::new(vec![
        ActionSegment::new("move", "Move", 80.0).active(true),
        ActionSegment::new("play", "Play", 72.0),
    ])
    .gap(8.0);
    let mut ctx = UIRenderContext::new_headless(240, 80, Theme::light());

    Component::render(&mut group, &mut ctx);

    let fills = ctx.shape_renderer.debug_fill_rects();
    assert!(fills.iter().any(|entry| entry.rect.width == 80.0));
    assert!(fills.iter().any(|entry| entry.rect.width == 72.0));
}

#[test]
fn action_segment_group_uses_style_props_for_state_overrides() {
    let active_color = [0.9, 0.2, 0.1, 1.0];
    let mut group = ActionSegmentGroup::new(vec![
        ActionSegment::new("move", "Move", 80.0)
            .active(true)
            .active_style(StyleProps::new().background(active_color)),
        ActionSegment::new("play", "Play", 72.0),
    ]);
    let mut ctx = UIRenderContext::new_headless(240, 80, Theme::light());

    Component::render(&mut group, &mut ctx);

    assert!(
        ctx.shape_renderer
            .debug_fill_rects()
            .iter()
            .any(|entry| entry.color == active_color)
    );
}
