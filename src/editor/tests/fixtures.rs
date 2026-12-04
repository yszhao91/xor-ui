//! 原所有者的fixtures职责；复用同一模型和执行合同。
use super::*;

pub(super) fn transform_component() -> InspectorComponent {
    InspectorComponent::new(
        "transform",
        "Transform",
        vec![
            InspectorProperty::new(
                "name",
                "Name",
                InspectorValue::Text("Player".to_string()),
                InspectorEditorKind::Text,
            ),
            InspectorProperty::new(
                "position",
                "Position",
                InspectorValue::Vector(vec![0.0, 1.0, 2.0]),
                InspectorEditorKind::Vector,
            ),
            InspectorProperty::new(
                "speed",
                "Speed",
                InspectorValue::Number(6.0),
                InspectorEditorKind::Number,
            ),
        ],
    )
    .removable(false)
}

pub(super) fn renderer_component() -> InspectorComponent {
    InspectorComponent::new(
        "renderer",
        "Mesh Renderer",
        vec![InspectorProperty::new(
            "visible",
            "Visible",
            InspectorValue::Bool(true),
            InspectorEditorKind::Checkbox,
        )],
    )
}

pub(super) fn document(entity: &str) -> InspectorDocument {
    InspectorDocument::new(
        vec![entity.to_string()],
        vec![transform_component(), renderer_component()],
    )
}
