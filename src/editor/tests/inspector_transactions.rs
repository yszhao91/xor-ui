//! Inspector真实拖动与组件动作合同，保留原Session历史和Toolbar撤销路径。
use super::*;
use crate::general::property_grid::test_geometry::section_action_world_rects;

fn rect_center(rect: crate::Rect) -> Point {
    Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

#[test]
fn editor_inspector_routes_component_order_remove_and_toolbar_undo_through_one_session() {
    let mut inspector = EditorInspector::new(InspectorSession::new(document("player")));
    inspector.set_size(320.0, 420.0);
    inspector.update_transform(&Transform2D::identity());
    let mut ctx = EventCtx::default();

    // 原分节动作矩形随响应式属性行变化，真实点击仍走唯一Session事务。
    let (up, _, _) = section_action_world_rects(inspector.property_grid(), "renderer");
    assert_eq!(
        inspector.handle_event(&mut ctx, &UiEvent::pointer_click(rect_center(up))),
        crate::EventPropagation::Stop
    );
    assert_eq!(inspector.session().document().components[0].id, "renderer");

    let undo = UiEvent::pointer_click(Point::new(261.0, 23.0));
    inspector.handle_event(&mut ctx, &undo);
    assert_eq!(inspector.session().document().components[0].id, "transform");

    let (_, _, remove) = section_action_world_rects(inspector.property_grid(), "renderer");
    assert_eq!(
        inspector.handle_event(&mut ctx, &UiEvent::pointer_click(rect_center(remove))),
        crate::EventPropagation::Stop
    );
    assert_eq!(inspector.component_count(), 1);
    inspector.handle_event(&mut ctx, &undo);
    assert_eq!(inspector.component_count(), 2);
}

#[test]
fn editor_inspector_numeric_drag_updates_live_and_toolbar_undoes_as_one_command() {
    let mut inspector = EditorInspector::new(InspectorSession::new(document("player")));
    inspector.set_size(320.0, 420.0);
    inspector.update_transform(&Transform2D::identity());
    let mut ctx = EventCtx::default();
    let field = inspector
        .property_field_world_rect("speed")
        .expect("实际速度字段");
    let start = rect_center(field);
    let end = Point::new(start.x + 16.0, start.y);

    assert_eq!(
        inspector.handle_event(&mut ctx, &UiEvent::pointer_down(start)),
        crate::EventPropagation::Stop
    );
    assert_eq!(
        inspector.handle_event(&mut ctx, &UiEvent::pointer_move(end)),
        crate::EventPropagation::Stop
    );
    assert_eq!(
        inspector
            .session()
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Number(8.0))
    );
    assert_eq!(
        inspector.handle_event(&mut ctx, &UiEvent::pointer_up(end)),
        crate::EventPropagation::Stop
    );

    inspector.handle_event(&mut ctx, &UiEvent::pointer_click(Point::new(261.0, 23.0)));
    assert_eq!(
        inspector
            .session()
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Number(6.0))
    );
}
