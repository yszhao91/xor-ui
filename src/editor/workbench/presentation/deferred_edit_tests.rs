use xor_ui::core::{Component, KeyCode, TextEvent, Transform2D, UiEvent, UiRuntime};
use xor_ui::{
    InspectorComponent, InspectorDocument, InspectorEditorKind, InspectorProperty, InspectorValue,
};

use super::*;

#[test]
fn host_synchronization_activates_and_commits_requested_numeric_edit() {
    let mut workbench = EditorWorkbench::new(960.0, 640.0);
    let document = InspectorDocument::new(
        vec!["constraint:1".to_string()],
        vec![InspectorComponent::new(
            "constraint",
            "尺寸约束",
            vec![InspectorProperty::new(
                "value",
                "尺寸值",
                InspectorValue::Number(42.0),
                InspectorEditorKind::Number,
            )],
        )],
    );
    assert!(
        workbench.replace_scene_model(
            EditorSceneModel::new(
                vec![EditorEntity::new("constraint:1", "长度")],
                vec![document],
            )
            .selected(["constraint:1"]),
        )
    );
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    workbench.request_inspector_property_edit("value");

    let mut runtime = UiRuntime::new(workbench);
    let synchronized = runtime.synchronize();
    assert!(synchronized.focused.is_some());
    assert!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .expect("工作台根组件")
            .read_state(|state| state.selected_inspector().text_input_is_active())
    );

    assert!(
        runtime
            .dispatch_event(&UiEvent::Text(TextEvent::new("40")))
            .consumed
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Enter))
            .consumed
    );

    let update = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .expect("工作台根组件")
        .take_inspector_update()
        .expect("提交后必须生成 Inspector 更新");
    let value = update
        .documents
        .iter()
        .flat_map(|document| &document.components)
        .flat_map(|component| &component.properties)
        .find(|property| property.id == "value")
        .map(|property| &property.value);
    assert_eq!(value, Some(&InspectorValue::Number(40.0)));
}

fn numeric_document(id: &str, value: f64) -> InspectorDocument {
    InspectorDocument::new(
        vec![id.into()],
        vec![InspectorComponent::new(
            "numeric",
            "数值",
            vec![InspectorProperty::new(
                "value",
                "值",
                InspectorValue::Number(value),
                InspectorEditorKind::Number,
            )],
        )],
    )
}

fn workbench(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

#[test]
fn no_tool_publication_preserves_host_numeric_focus_request_without_pointer() {
    let mut w = EditorWorkbench::new(960.0, 640.0);
    assert!(
        w.replace_scene_model(
            EditorSceneModel::new(
                vec![EditorEntity::new("old", "原对象")],
                vec![numeric_document("old", 10.0)],
            )
            .selected(["old"]),
        )
    );
    w.update_transform(&Transform2D::identity());
    w.layout();
    // 与原App创建后处理顺序相同：定位意图先排队，随后才发布新作者选区。
    assert!(w.request_inspector_property_edit("value"));
    assert!(
        w.replace_scene_model(
            EditorSceneModel::new(
                vec![EditorEntity::new("new", "新对象")],
                vec![numeric_document("new", 20.0)],
            )
            .selected(["new"]),
        )
    );
    assert_eq!(
        w.read_state(|s| s.inspector_edit_request.clone()),
        Some("value".into())
    );
    let mut runtime = UiRuntime::new(w);
    assert!(runtime.synchronize().focused.is_some());
    assert!(workbench(&mut runtime).read_state(|s| s.selected_inspector().text_input_is_active()));
    assert!(
        runtime
            .dispatch_event(&UiEvent::Text(TextEvent::new("129")))
            .consumed
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Enter))
            .consumed
    );
    let update = workbench(&mut runtime).take_inspector_update().unwrap();
    assert_eq!(update.selected_entity_ids, ["new"]);
    assert_eq!(
        update.documents[0]
            .property("numeric", "value")
            .unwrap()
            .value,
        InspectorValue::Number(129.0)
    );
    assert!(workbench(&mut runtime).take_inspector_update().is_none());
}

#[test]
fn selection_change_retires_original_numeric_draft_and_does_not_revive_it() {
    let mut w = EditorWorkbench::new(960.0, 640.0);
    assert!(
        w.replace_scene_model(
            EditorSceneModel::new(
                vec![EditorEntity::new("a", "甲"), EditorEntity::new("b", "乙")],
                vec![numeric_document("a", 10.0), numeric_document("b", 20.0)],
            )
            .selected(["a"]),
        )
    );
    w.update_transform(&Transform2D::identity());
    w.layout();
    assert!(w.request_inspector_property_edit("value"));
    let mut runtime = UiRuntime::new(w);
    runtime.synchronize();
    let old_focus = runtime.focused().expect("原数值Input必须真实获得焦点");
    assert!(
        runtime
            .dispatch_event(&UiEvent::Text(TextEvent::new("99")))
            .consumed
    );
    assert!(workbench(&mut runtime).read_state(|s| s.selected_inspector().text_input_is_active()));
    // 宿主发布真实选区变化；没有新的定位请求，也没有提前提交旧草稿。
    assert!(workbench(&mut runtime).set_selected_entity_ids(["b"], "b"));
    runtime.synchronize();
    assert_ne!(runtime.focused(), Some(old_focus));
    assert!(!workbench(&mut runtime).read_state(|s| s.selected_inspector().text_input_is_active()));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("77")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(workbench(&mut runtime).take_inspector_update().is_none());
    assert_eq!(
        workbench(&mut runtime).read_state(|s| s.selected_property("value").cloned()),
        Some(InspectorValue::Number(20.0))
    );
    assert!(workbench(&mut runtime).set_selected_entity_ids(["a"], "a"));
    runtime.synchronize();
    assert!(!workbench(&mut runtime).read_state(|s| s.selected_inspector().text_input_is_active()));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(workbench(&mut runtime).take_inspector_update().is_none());
    assert_eq!(
        workbench(&mut runtime).read_state(|s| s.selected_property("value").cloned()),
        Some(InspectorValue::Number(10.0))
    );
}
