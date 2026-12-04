//! 菜单与属性选择同时打开时，原工作台事件链必须把导航交给最上层菜单。
use super::{fixture::*, *};
use crate::{
    InspectorComponent, InspectorDocument, InspectorEditorKind, InspectorProperty,
    InspectorSession, InspectorValue, UiRuntime,
};
#[test]
fn workbench_open_menu_navigation_precedes_active_inspector_select() {
    let mut workbench = reference_menu_workbench(1000.0, 700.0);
    let document = InspectorDocument::new(
        vec!["player".into()],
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
    workbench.with_state(|state| {
        state
            .selected_inspector_mut()
            .replace_session(InspectorSession::new(document))
    });
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let field = workbench
        .inspector_property_field_world_rect("mode")
        .unwrap();
    let mut runtime = UiRuntime::new(workbench);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        field.x + field.width / 2.0,
        field.y + field.height / 2.0,
    )));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert!(workbench.read_state(|state| state.selected_inspector().property_popup_is_open()));
    let file = workbench.menu.command_rect("file").unwrap();
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        file.x + file.width / 2.0,
        file.y + file.height / 2.0,
    )));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
    let outcome = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(outcome.consumed);
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert_eq!(
        workbench.take_host_commands()[0].key,
        "file/new_project_3d",
        "菜单确认应派发其原宿主命令"
    );
    assert_eq!(
        workbench.read_state(|state| state
            .selected_inspector()
            .value("mode")
            .unwrap()
            .display_text()),
        "A"
    );
}
