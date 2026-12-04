//! 设置领域模型与 Inspector 文档之间的双向转换。

use super::*;

pub(super) fn inspector_from_model(model: &EditorSettingsModel) -> EditorInspector {
    let components = model
        .sections
        .iter()
        .map(|section| {
            let properties = section
                .fields
                .iter()
                .map(|field| {
                    InspectorProperty::new(
                        format!("{}/{}", section.key, field.key),
                        field.label.clone(),
                        to_inspector_value(&field.value),
                        editor_kind(&field.value),
                    )
                    .with_default(to_inspector_value(&field.default_value))
                    .read_only(field.read_only)
                })
                .collect();
            InspectorComponent::new(section.key.clone(), section.label.clone(), properties)
                .removable(false)
        })
        .collect();
    EditorInspector::new(InspectorSession::new(InspectorDocument::new(
        vec!["settings".to_string()],
        components,
    )))
}

pub(super) fn model_from_inspector(
    original: &EditorSettingsModel,
    inspector: &EditorInspector,
) -> EditorSettingsModel {
    let mut model = original.clone();
    model.revision = model.revision.wrapping_add(1);
    for section in &mut model.sections {
        for field in &mut section.fields {
            if let Some(value) = inspector
                .session()
                .document()
                .property(&section.key, &format!("{}/{}", section.key, field.key))
                .and_then(|property| from_inspector_value(&property.value, &field.value))
            {
                field.value = value;
            }
        }
    }
    model
}

fn to_inspector_value(value: &EditorSettingValue) -> InspectorValue {
    match value {
        EditorSettingValue::Bool(value) => InspectorValue::Bool(*value),
        EditorSettingValue::Number(value) => InspectorValue::Number(*value),
        EditorSettingValue::Text(value) => InspectorValue::Text(value.clone()),
        EditorSettingValue::Choice { selected, options } => InspectorValue::Select {
            selected: selected.clone(),
            options: options.clone(),
        },
    }
}

fn from_inspector_value(
    value: &InspectorValue,
    original: &EditorSettingValue,
) -> Option<EditorSettingValue> {
    match (value, original) {
        (InspectorValue::Bool(value), _) => Some(EditorSettingValue::Bool(*value)),
        (InspectorValue::Number(value), _) => Some(EditorSettingValue::Number(*value)),
        (InspectorValue::Text(value), _) => Some(EditorSettingValue::Text(value.clone())),
        (InspectorValue::Select { selected, options }, _) => Some(EditorSettingValue::Choice {
            selected: selected.clone(),
            options: options.clone(),
        }),
        _ => None,
    }
}

fn editor_kind(value: &EditorSettingValue) -> InspectorEditorKind {
    match value {
        EditorSettingValue::Bool(_) => InspectorEditorKind::Checkbox,
        EditorSettingValue::Number(_) => InspectorEditorKind::Number,
        EditorSettingValue::Text(_) => InspectorEditorKind::Text,
        EditorSettingValue::Choice { .. } => InspectorEditorKind::Select,
    }
}
