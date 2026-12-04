//! 从真实运行时指针到连续事务，确认一次撤销，取消恢复原空值。
use super::*;
use crate::{ColorPicker, InspectorEditorKind, InspectorProperty, Theme, UiRuntime};
fn root(runtime: &mut UiRuntime) -> &mut EditorInspector {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn popup(runtime: &mut UiRuntime) -> Rect {
    let mut rect = None;
    root(runtime).grid.visit_children_mut(&mut |c| {
        if let Some(p) = c.as_any_mut().downcast_mut::<ColorPicker>() {
            rect = Some(p.popup_world_rect());
        }
    });
    rect.unwrap()
}
fn make(value: InspectorValue) -> UiRuntime {
    let mut inspector = EditorInspector::new(InspectorSession::new(InspectorDocument::new(
        vec!["object".into()],
        vec![InspectorComponent::new(
            "material",
            "材质",
            vec![InspectorProperty::new(
                "tint",
                "颜色",
                value,
                InspectorEditorKind::Color,
            )],
        )],
    )));
    inspector.set_size(420.0, 650.0);
    inspector.update_transform(&crate::Transform2D::identity());
    let mut runtime = UiRuntime::new(inspector);
    runtime.render(&mut UIRenderContext::new_headless(
        1000,
        800,
        Theme::light(),
    ));
    runtime
}
fn open(runtime: &mut UiRuntime) {
    let r = root(runtime).property_field_world_rect("tint").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        r.x + 30.0,
        r.y + r.height / 2.0,
    )));
}
#[test]
fn color_confirm_is_one_undo_and_escape_restores_original_inherited_empty_text() {
    let original = InspectorValue::Text(String::new());
    let mut runtime = make(original.clone());
    open(&mut runtime);
    let p = popup(&mut runtime);
    assert!(!root(&mut runtime).session.can_undo());
    for x in [80.0, 150.0, 200.0] {
        runtime.dispatch_event(&UiEvent::pointer_click(Point::new(p.x + x, p.y + 100.0)));
    }
    assert_ne!(root(&mut runtime).value("tint"), Some(&original));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert_eq!(root(&mut runtime).value("tint"), Some(&original));
    assert!(!root(&mut runtime).session.can_undo());
    open(&mut runtime);
    let p = popup(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        p.x + 160.0,
        p.y + 100.0,
    )));
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        p.right() - 70.0,
        p.bottom() - 21.0,
    )));
    assert!(runtime.overlays().is_empty());
    assert!(root(&mut runtime).session.can_undo());
    assert_eq!(
        runtime.focused(),
        root(&mut runtime).grid.focus_registration().map(|f| f.id)
    );
    let mut undo = crate::KeyboardEvent::new(KeyCode::Z, crate::KeyboardEventType::Down);
    undo.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(undo));
    assert_eq!(root(&mut runtime).value("tint"), Some(&original));
    assert!(!root(&mut runtime).session.can_undo());
    let mut redo = crate::KeyboardEvent::new(KeyCode::Y, crate::KeyboardEventType::Down);
    redo.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(redo));
    assert_ne!(root(&mut runtime).value("tint"), Some(&original));
}
#[test]
fn color_outside_click_cancels_preview_and_retains_original_author_type() {
    let original = InspectorValue::Color([0.2, 0.4, 0.8, 0.5]);
    let mut runtime = make(original.clone());
    open(&mut runtime);
    let p = popup(&mut runtime);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        p.x + 180.0,
        p.y + 100.0,
    )));
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(800.0, 700.0)));
    assert!(runtime.overlays().is_empty());
    assert_eq!(root(&mut runtime).value("tint"), Some(&original));
    assert!(!root(&mut runtime).session.can_undo());
}
