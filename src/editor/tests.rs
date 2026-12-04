use super::*;
use crate::{
    AssetReference, Component, EventCtx, KeyCode, Point, TextEvent, Transform2D, UiEvent, UiRuntime,
};

#[test]
fn session_supports_free_text_numbers_and_complete_history() {
    let mut session = InspectorSession::new(document("player"));

    assert!(
        session
            .edit_text("transform", "name", "Player Start")
            .unwrap()
    );
    assert!(session.edit_text("transform", "speed", "12.75").unwrap());
    assert_eq!(
        session
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Number(12.75))
    );
    assert!(session.undo());
    assert_eq!(
        session
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Number(6.0))
    );
    assert!(session.redo());
    assert!(session.reset_property("transform", "speed"));
    assert!(session.remove_component("renderer"));
    assert!(session.undo());
    assert!(
        session
            .document()
            .components
            .iter()
            .any(|item| item.id == "renderer")
    );
}

#[test]
fn document_supports_search_order_and_versioned_serialization() {
    let mut document = document("player");
    assert_eq!(document.matching_component_indices("speed"), vec![0]);
    assert!(document.move_component("renderer", -1));
    assert_eq!(document.components[0].id, "renderer");

    let json = document.to_json_pretty().expect("serialize inspector");
    let restored = InspectorDocument::from_json(&json).expect("deserialize inspector");
    assert_eq!(restored, document);

    let incompatible = json.replace("\"schema_version\": 1", "\"schema_version\": 999");
    assert!(matches!(
        InspectorDocument::from_json(&incompatible),
        Err(InspectorSerializationError::UnsupportedVersion { .. })
    ));
}

#[test]
fn multi_selection_marks_only_different_values_as_mixed() {
    let left = document("player");
    let mut right = document("enemy");
    assert!(right.set_value("transform", "speed", InspectorValue::Number(3.0)));

    let merged = InspectorDocument::merge_selection(&[left, right]).expect("merged selection");
    assert_eq!(merged.selected_entity_ids, vec!["player", "enemy"]);
    assert_eq!(
        merged
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Mixed)
    );
    assert_eq!(
        merged
            .property("transform", "name")
            .map(|property| &property.value),
        Some(&InspectorValue::Text("Player".to_string()))
    );
}

#[test]
fn multi_selection_writes_values_to_every_target_and_restores_differences_on_undo() {
    let left = document("player");
    let mut right = document("enemy");
    assert!(right.set_value("transform", "speed", InspectorValue::Number(3.0)));
    let mut session =
        InspectorSession::from_selection(vec![left, right]).expect("multi-selection session");

    assert_eq!(session.selection_count(), 2);
    assert!(session.set_value("transform", "speed", InspectorValue::Number(10.0)));
    assert!(session.selection_documents().iter().all(|document| {
        document
            .property("transform", "speed")
            .is_some_and(|property| property.value == InspectorValue::Number(10.0))
    }));
    assert_eq!(
        session
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Number(10.0))
    );

    assert!(session.undo());
    assert_eq!(
        session
            .selection_documents()
            .iter()
            .map(|document| {
                document
                    .property("transform", "speed")
                    .map(|property| property.value.clone())
                    .expect("speed")
            })
            .collect::<Vec<_>>(),
        vec![InspectorValue::Number(6.0), InspectorValue::Number(3.0)]
    );
    assert_eq!(
        session
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Mixed)
    );
    assert!(session.redo());
    assert!(session.selection_documents().iter().all(|document| {
        document
            .property("transform", "speed")
            .is_some_and(|property| property.value == InspectorValue::Number(10.0))
    }));
}

#[test]
fn continuous_numeric_preview_coalesces_into_one_history_entry() {
    let mut session = InspectorSession::new(document("player"));
    assert!(session.preview_value("transform", "speed", InspectorValue::Number(7.0)));
    assert!(session.preview_value("transform", "speed", InspectorValue::Number(8.0)));
    assert!(session.preview_value("transform", "speed", InspectorValue::Number(9.0)));
    assert!(session.commit_continuous_edit());
    assert_eq!(
        session
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Number(9.0))
    );
    assert!(session.undo());
    assert_eq!(
        session
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Number(6.0))
    );
    assert!(!session.undo(), "drag previews must produce one undo entry");
}

#[test]
fn editor_inspector_commits_text_and_toolbar_undo() {
    let mut inspector = EditorInspector::new(InspectorSession::new(document("player")));
    inspector.set_size(320.0, 420.0);
    inspector.update_transform(&Transform2D::identity());
    let mut ctx = EventCtx::default();

    // 第一个属性字段：toolbar 46 + header 30 + row 中点。
    assert_eq!(
        inspector.handle_event(&mut ctx, &UiEvent::pointer_click(Point::new(190.0, 91.0))),
        crate::EventPropagation::Stop
    );
    for _ in 0.."Player".chars().count() {
        inspector.handle_event(&mut ctx, &UiEvent::key_down(KeyCode::Backspace));
    }
    inspector.handle_event(&mut ctx, &UiEvent::Text(TextEvent::new("Hero")));
    inspector.handle_event(&mut ctx, &UiEvent::key_down(KeyCode::Enter));

    assert_eq!(
        inspector
            .session()
            .document()
            .property("transform", "name")
            .map(|property| &property.value),
        Some(&InspectorValue::Text("Hero".to_string()))
    );

    inspector.handle_event(&mut ctx, &UiEvent::pointer_click(Point::new(261.0, 23.0)));
    assert_eq!(
        inspector
            .session()
            .document()
            .property("transform", "name")
            .map(|property| &property.value),
        Some(&InspectorValue::Text("Player".to_string()))
    );
}

#[test]
fn editor_inspector_rejects_invalid_numbers_without_losing_the_edit() {
    let mut inspector = EditorInspector::new(InspectorSession::new(document("player")));
    inspector.set_size(320.0, 420.0);
    inspector.update_transform(&Transform2D::identity());
    let mut ctx = EventCtx::default();

    let field = inspector
        .property_field_world_rect("speed")
        .expect("实际速度字段");
    let point = Point::new(field.x + field.width / 2.0, field.y + field.height / 2.0);
    assert_eq!(
        inspector.handle_event(&mut ctx, &UiEvent::pointer_click(point)),
        crate::EventPropagation::Stop
    );
    inspector.handle_event(&mut ctx, &UiEvent::key_down(KeyCode::Backspace));
    inspector.handle_event(&mut ctx, &UiEvent::Text(TextEvent::new("not-a-number")));
    inspector.handle_event(&mut ctx, &UiEvent::key_down(KeyCode::Enter));

    assert!(inspector.last_error().is_some());
    assert_eq!(
        inspector
            .session()
            .document()
            .property("transform", "speed")
            .map(|property| &property.value),
        Some(&InspectorValue::Number(6.0))
    );
    assert_eq!(
        inspector.handle_event(&mut ctx, &UiEvent::key_down(KeyCode::Escape)),
        crate::EventPropagation::Stop
    );
    assert!(inspector.last_error().is_none());
}

#[test]
fn editor_inspector_emits_typed_asset_request_and_accepts_host_response() {
    let asset = AssetReference::new("Material", "player_material", "player.mat");
    let document = InspectorDocument::new(
        vec!["player".to_string()],
        vec![InspectorComponent::new(
            "renderer",
            "Renderer",
            vec![InspectorProperty::new(
                "material",
                "Material",
                InspectorValue::Asset(asset.clone()),
                InspectorEditorKind::Asset,
            )],
        )],
    );
    let mut inspector = EditorInspector::new(InspectorSession::new(document));
    inspector.set_size(320.0, 220.0);
    inspector.update_transform(&Transform2D::identity());
    let mut runtime = UiRuntime::new(inspector);

    let outcome = runtime.dispatch_event(&UiEvent::pointer_click(Point::new(190.0, 99.0)));
    let action = outcome
        .application_actions
        .iter()
        .find(|action| action.name == INSPECTOR_ASSET_PICKER_ACTION)
        .expect("typed asset picker application action");
    let request: AssetPickerRequest =
        serde_json::from_str(action.payload.as_deref().expect("request payload"))
            .expect("valid request payload");
    assert_eq!(request.selected_entity_ids, vec!["player"]);
    assert_eq!(request.component_id, "renderer");
    assert_eq!(request.property_id, "material");
    assert_eq!(request.current, asset);

    let replacement = AssetReference::new("Material", "weapon_material", "weapon.mat");
    let inspector = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorInspector>()
        .expect("editor inspector root");
    assert!(inspector.assign_asset("renderer", "material", replacement.clone()));
    assert_eq!(
        inspector.value("material"),
        Some(&InspectorValue::Asset(replacement))
    );
    assert!(inspector.session().can_undo());
}

mod inspector_transactions;

#[path = "tests/fixtures.rs"]
mod fixtures;
use fixtures::document;
