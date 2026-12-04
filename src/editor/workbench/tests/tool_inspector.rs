//! 工具表单测试的原工作台夹具；不创建假实体或第二种输入树。
use super::{fixture::*, *};
use crate::{
    AssetPickerRequest, AssetPickerResult, AssetReference, InspectorComponent, InspectorDocument,
    InspectorDocumentScope, InspectorEditorKind, InspectorProperty, InspectorValue, UiRuntime,
};

mod contract;
mod runtime;

fn document(id: &str) -> InspectorDocument {
    InspectorDocument::new(
        vec![],
        vec![InspectorComponent::new(
            "tool",
            "线工具",
            vec![
                InspectorProperty::new(
                    "plane",
                    "工作平面",
                    InspectorValue::Select {
                        selected: "XY".into(),
                        options: vec!["XY".into(), "YZ".into(), "ZX".into()],
                    },
                    InspectorEditorKind::Select,
                ),
                InspectorProperty::new(
                    "length",
                    "长度",
                    InspectorValue::Number(2.0),
                    InspectorEditorKind::Number,
                ),
                InspectorProperty::new(
                    "material",
                    "材质",
                    InspectorValue::Asset(AssetReference::empty("Material")),
                    InspectorEditorKind::Asset,
                ),
            ],
        )],
    )
    .tool_scope(id, "线工具配置")
}

fn mount(workbench: &EditorWorkbench, selected: &[&str], tool: Option<InspectorDocument>) -> bool {
    let revisions = workbench.scene_revisions();
    workbench.apply_scene_patch(EditorScenePatch {
        revisions: EditorSceneRevisions {
            selection: revisions.selection + 1,
            ..revisions
        },
        selection: Some(EditorSelectionPatch {
            selected_entity_ids: selected.iter().map(|id| id.to_string()).collect(),
            primary_entity_id: selected.last().map(|id| id.to_string()),
            inspector_documents: tool.into_iter().collect(),
        }),
        ..Default::default()
    })
}

fn workbench(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn field(workbench: &mut EditorWorkbench, key: &str) -> Point {
    let rect = workbench
        .inspector_property_field_world_rect(key)
        .expect("Tool字段须由真实Inspector布局产生");
    Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

fn control_a() -> UiEvent {
    UiEvent::Keyboard(KeyboardEvent {
        key: KeyCode::A,
        event_type: KeyboardEventType::Down,
        ctrl: true,
        shift: false,
        alt: false,
        meta: false,
        repeat: false,
    })
}
