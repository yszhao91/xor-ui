//! 原Inspector作者历史证明：普通Text字段第一手势直接拖选，不先Click或补render。
use super::*;
use crate::{InspectorEditorKind, InspectorProperty, Theme, Transform2D, UiRuntime};
fn root(runtime: &mut UiRuntime) -> &mut EditorInspector {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn inline_state(inspector: &mut EditorInspector) -> (crate::ComponentId, usize, Option<String>) {
    let mut state = None;
    inspector.grid.visit_children_mut(&mut |child| {
        if let Some(input) = child.as_any_mut().downcast_mut::<Input>() {
            state = Some((input.id(), input.cursor_position, input.selected_text()));
        }
    });
    state.expect("唯一原Input应保持存活")
}
#[test]
fn inspector_text_first_pointer_drag_uses_real_metrics_without_author_history() {
    let document = InspectorDocument::new(
        vec!["entity".into()],
        vec![InspectorComponent::new(
            "identity",
            "对象",
            vec![InspectorProperty::new(
                "name",
                "名称",
                InspectorValue::Text("A你BC é".into()),
                InspectorEditorKind::Text,
            )],
        )],
    );
    let mut inspector = EditorInspector::new(InspectorSession::new(document.clone()));
    inspector.set_size(520.0, 240.0);
    inspector.transform.set_position(25.0, 40.0);
    inspector.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(inspector);
    let mut render = UIRenderContext::new_headless(620, 360, Theme::light());
    runtime.render(&mut render);
    assert!(!root(&mut runtime).grid.is_editing_text_field());
    let rect = root(&mut runtime)
        .property_field_world_rect("name")
        .unwrap();
    let point = Point::new(
        rect.x + 8.0 + render.measure_text("A", 13.0) + 0.1,
        rect.y + rect.height / 2.0,
    );
    let down = runtime.dispatch_event(&UiEvent::pointer_down(point));
    let (id, cursor, _) = inline_state(root(&mut runtime));
    assert_eq!(cursor, 1);
    assert_eq!(down.focused, Some(id));
    assert_eq!(down.pointer_capture, Some(id));
    let partial = Point::new(
        rect.x + 8.0 + render.measure_text("A你B", 13.0) - 0.1,
        point.y,
    );
    runtime.dispatch_event(&UiEvent::pointer_move(partial));
    assert_eq!(inline_state(root(&mut runtime)).2.as_deref(), Some("你B"));
    let outside = Point::new(rect.right() + 700.0, rect.bottom() + 150.0);
    runtime.dispatch_event(&UiEvent::pointer_move(outside));
    let up = runtime.dispatch_event(&UiEvent::pointer_up(outside));
    assert!(up.pointer_capture.is_none());
    assert_eq!(up.focused, Some(id));
    assert_eq!(
        inline_state(root(&mut runtime)).2.as_deref(),
        Some("你BC é")
    );
    assert_eq!(root(&mut runtime).session.document(), &document);
    assert!(!root(&mut runtime).session.can_undo());
    assert!(!root(&mut runtime).take_changed());
    runtime.dispatch_event(&UiEvent::Window(crate::WindowEvent::Unfocused));
    assert!(runtime.pointer_capture().is_none());
    assert!(!root(&mut runtime).grid.is_editing_text_field());
    assert_eq!(root(&mut runtime).session.document(), &document);
    assert!(!root(&mut runtime).session.can_undo());
    assert!(!root(&mut runtime).take_changed());
}
