//! 原UiRuntime/Inspector事务链验证真实动态Select焦点、弹层与撤销。
use super::*;
use crate::{InspectorEditorKind, InspectorProperty, Transform2D, UiRuntime};
fn inspector() -> EditorInspector {
    let document = InspectorDocument::new(
        vec!["object".into()],
        vec![InspectorComponent::new(
            "view",
            "视图",
            vec![InspectorProperty::new(
                "mode",
                "模式",
                InspectorValue::Select {
                    selected: "A".into(),
                    options: vec!["A".into(), "B".into()],
                },
                InspectorEditorKind::Select,
            )],
        )],
    );
    let mut inspector = EditorInspector::new(InspectorSession::new(document));
    inspector.set_size(320.0, 140.0);
    inspector.transform.set_position(20.0, 30.0);
    inspector.update_transform(&Transform2D::identity());
    inspector
}
fn root(runtime: &mut UiRuntime) -> &mut EditorInspector {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorInspector>()
        .unwrap()
}
fn open(runtime: &mut UiRuntime) {
    let rect = root(runtime).property_field_world_rect("mode").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        rect.x + rect.width / 2.0,
        rect.y + rect.height / 2.0,
    )));
    assert!(root(runtime).property_popup_is_open());
}
#[test]
fn inspector_select_real_runtime_restores_new_grid_focus_and_undoes_once() {
    let mut runtime = UiRuntime::new(inspector());
    open(&mut runtime);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        root(&mut runtime).value("mode").unwrap().display_text(),
        "B"
    );
    assert!(!root(&mut runtime).property_popup_is_open());
    let grid_id = root(&mut runtime).grid.focus_registration().unwrap().id;
    assert_eq!(runtime.focused(), Some(grid_id));
    let mut undo = crate::KeyboardEvent::new(KeyCode::Z, crate::KeyboardEventType::Down);
    undo.ctrl = true;
    runtime.dispatch_event(&UiEvent::Keyboard(undo));
    assert_eq!(
        root(&mut runtime).value("mode").unwrap().display_text(),
        "A"
    );
    assert!(
        !root(&mut runtime).session.can_undo(),
        "一次确认只生成一次作者历史"
    );
}
#[test]
fn inspector_select_real_runtime_outside_panel_option_is_consumed_and_escape_is_noop() {
    let mut runtime = UiRuntime::new(inspector());
    let mut render = UIRenderContext::new_headless(500, 400, crate::Theme::light());
    runtime.render(&mut render);
    open(&mut runtime);
    let popup = runtime.overlays().last().unwrap().bounds;
    let point = Point::new(popup.x + popup.width / 2.0, popup.bottom() - 16.0);
    assert!(point.y > 170.0, "真实选项应越过140高Inspector的底部");
    assert!(root(&mut runtime).property_popup_contains_world_point(point));
    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(outcome.consumed);
    assert_eq!(
        root(&mut runtime).value("mode").unwrap().display_text(),
        "B"
    );
    let before = root(&mut runtime).session.document().clone();
    open(&mut runtime);
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(!root(&mut runtime).property_popup_is_open());
    assert_eq!(root(&mut runtime).session.document(), &before);
}
