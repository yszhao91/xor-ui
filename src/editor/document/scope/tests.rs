//! 工具文档兼容性、身份与原选择合并合同。
use crate::{
    InspectorComponent, InspectorDocument, InspectorEditorKind, InspectorProperty, InspectorValue,
};

fn document(id: &str, value: f64) -> InspectorDocument {
    InspectorDocument::new(
        vec![id.into()],
        vec![InspectorComponent::new(
            "settings",
            "设置",
            vec![InspectorProperty::new(
                "number",
                "数值",
                InspectorValue::Number(value),
                InspectorEditorKind::Number,
            )],
        )],
    )
}

#[test]
fn selection_json_keeps_old_shape_and_tool_roundtrips_full_identity() {
    let selection = document("entity", 2.0);
    let original = selection.to_json_pretty().unwrap();
    assert!(!original.contains("\"scope\""));
    assert_eq!(InspectorDocument::from_json(&original).unwrap(), selection);
    let tool = InspectorDocument::new(vec![], selection.components.clone())
        .tool_scope("doc/epoch/7", "工作平面");
    assert_eq!(
        InspectorDocument::from_json(&tool.to_json_pretty().unwrap()).unwrap(),
        tool
    );
    assert!(tool.selected_entity_ids.is_empty());
}

#[test]
fn tool_scope_rejects_blank_identity_unknown_fields_and_duplicate_properties() {
    for (id, title) in [(" ", "工具"), ("doc/1", "\t")] {
        let invalid = document("entity", 2.0).tool_scope(id, title);
        assert!(InspectorDocument::from_json(&invalid.to_json_pretty().unwrap()).is_err());
    }
    let mut value =
        serde_json::to_value(document("entity", 2.0).tool_scope("doc/1", "工具")).unwrap();
    value["scope"]["selected_entity_ids"] = serde_json::json!(["fake"]);
    assert!(InspectorDocument::from_json(&value.to_string()).is_err());
    let mut invalid = document("entity", 2.0).tool_scope("doc/1", "工具");
    let property = invalid.components[0].properties[0].clone();
    invalid.components[0].properties.push(property);
    assert!(InspectorDocument::from_json(&invalid.to_json_pretty().unwrap()).is_err());
}

#[test]
fn tool_never_merges_with_entities_or_mutates_component_membership() {
    let selection = document("a", 2.0);
    let mut tool =
        InspectorDocument::new(vec![], selection.components.clone()).tool_scope("doc/1", "工具");
    assert_eq!(
        InspectorDocument::merge_selection(std::slice::from_ref(&tool)),
        Some(tool.clone())
    );
    assert!(InspectorDocument::merge_selection(&[tool.clone(), selection.clone()]).is_none());
    assert!(InspectorDocument::merge_selection(&[tool.clone(), tool.clone()]).is_none());
    let before = tool.clone();
    assert!(!tool.remove_component("settings"));
    assert!(!tool.add_component(InspectorComponent::new("extra", "额外", vec![])));
    assert!(!tool.move_component("settings", 1));
    assert_eq!(tool, before);
    let merged = InspectorDocument::merge_selection(&[selection, document("b", 3.0)]).unwrap();
    assert!(merged.scope.is_selection());
    assert_eq!(merged.selected_entity_ids, ["a", "b"]);
    assert_eq!(
        merged.property("settings", "number").unwrap().value,
        InspectorValue::Mixed
    );
}
