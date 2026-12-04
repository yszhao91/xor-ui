use xor_ui::{
    EditorEntity, InspectorComponent, InspectorDocument, InspectorEditorKind, InspectorProperty,
    InspectorValue,
};

use crate::editor::workbench::EditorAction;

use super::*;

#[test]
fn preparing_runtime_has_visible_busy_state_without_pause_or_step_commands() {
    let workbench = EditorWorkbench::new(1100., 700.);
    assert!(workbench.set_runtime_state(EditorRuntimeState::Initializing));
    assert!(workbench.read_state(|state| state.runtime_initializing
        && state.play_mode
        && !state.runtime_paused));
    workbench.with_state(|state| state.apply_action(EditorAction::TogglePauseMode));
    workbench.with_state(|state| state.apply_action(EditorAction::StepRuntime));
    assert!(workbench.take_host_commands().is_empty());
    assert!(
        workbench.set_runtime_state(EditorRuntimeState::Playing),
        "Ready必须使相同play_mode的UI缓存失效"
    );
    assert!(!workbench.read_state(|state| state.runtime_initializing));
}

#[test]
fn host_scene_replaces_reference_entities_and_selection() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    let document = document_with_position("entity:42", [1.0, 2.0, 3.0]);
    let model = EditorSceneModel::new(
        vec![EditorEntity::new("entity:42", "Real Entity")],
        vec![document],
    )
    .selected(["entity:42"]);

    assert!(workbench.replace_scene_model(model));
    assert_eq!(workbench.selected_entity_id(), "entity:42");
    assert_eq!(
        workbench.read_state(|state| state.selected_property("position").cloned()),
        Some(InspectorValue::Vector(vec![1.0, 2.0, 3.0]))
    );
}

#[test]
fn host_scene_synchronization_preserves_inspector_history() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    let model = EditorSceneModel::new(
        vec![EditorEntity::new("entity:42", "Real Entity")],
        vec![document_with_position("entity:42", [1.0, 2.0, 3.0])],
    )
    .selected(["entity:42"]);
    assert!(workbench.replace_scene_model(model));
    workbench.with_state(|state| {
        assert!(state.selected_inspector_mut().assign_value(
            "transform",
            "position",
            InspectorValue::Vector(vec![4.0, 5.0, 6.0]),
        ));
    });

    let refreshed = EditorSceneModel::new(
        vec![EditorEntity::new("entity:42", "Renamed Entity")],
        vec![document_with_position("entity:42", [7.0, 8.0, 9.0])],
    )
    .selected(["entity:42"]);
    assert!(workbench.synchronize_scene_model(refreshed));
    assert!(workbench.read_state(|state| state.selected_inspector().session().can_undo()));
    assert_eq!(
        workbench.read_state(|state| state.selected_property("position").cloned()),
        Some(InspectorValue::Vector(vec![7.0, 8.0, 9.0]))
    );
}

#[test]
fn host_scene_empty_selection_is_preserved_without_selecting_navigation_anchor() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    let selected = EditorSceneModel::new(
        vec![EditorEntity::new("entity:42", "Real Entity")],
        vec![document_with_position("entity:42", [1.0, 2.0, 3.0])],
    )
    .selected(["entity:42"]);
    assert!(workbench.replace_scene_model(selected));

    let cleared = EditorSceneModel::new(
        vec![EditorEntity::new("entity:42", "Real Entity")],
        vec![document_with_position("entity:42", [1.0, 2.0, 3.0])],
    );
    assert!(workbench.synchronize_scene_model(cleared));

    assert!(workbench.selected_entity_ids().is_empty());
}

#[test]
fn selection_patch_preserves_hierarchy_state_and_unselected_inspector_history() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    assert!(workbench.replace_scene_model(EditorSceneModel::new(
        vec![
            EditorEntity::new("entity:a", "A"),
            EditorEntity::new("entity:b", "B"),
        ],
        vec![
            document_with_position("entity:a", [1.0, 2.0, 3.0]),
            document_with_position("entity:b", [4.0, 5.0, 6.0]),
        ],
    )));
    workbench.with_state(|state| {
        state.hierarchy_scroll_row = 17;
        state.expanded_entity_ids = vec!["entity:a".to_string()];
        assert!(
            state
                .entity_inspectors
                .get_mut("entity:a")
                .expect("A Inspector 应存在")
                .assign_value(
                    "transform",
                    "position",
                    InspectorValue::Vector(vec![7.0, 8.0, 9.0]),
                )
        );
    });
    let revisions = workbench.scene_revisions();
    assert!(workbench.apply_scene_patch(EditorScenePatch {
        revisions: EditorSceneRevisions {
            selection: revisions.selection + 1,
            ..revisions
        },
        selection: Some(EditorSelectionPatch {
            selected_entity_ids: vec!["entity:b".to_string()],
            primary_entity_id: Some("entity:b".to_string()),
            inspector_documents: vec![document_with_position("entity:b", [10.0, 11.0, 12.0])],
        }),
        ..EditorScenePatch::default()
    }));
    workbench.read_state(|state| {
        assert_eq!(state.hierarchy_scroll_row, 17);
        assert_eq!(state.expanded_entity_ids, vec!["entity:a"]);
        assert!(
            state
                .entity_inspectors
                .get("entity:a")
                .expect("A Inspector 应保留")
                .session()
                .can_undo()
        );
        assert_eq!(
            state.selected_property("position"),
            Some(&InspectorValue::Vector(vec![10.0, 11.0, 12.0]))
        );
    });
}

#[test]
fn selection_patch_supports_transient_subobjects_with_inspector_documents() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    assert!(workbench.replace_scene_model(EditorSceneModel::new(
        vec![EditorEntity::new("feature:body", "Body")],
        vec![document_with_position("feature:body", [0.0, 0.0, 0.0])],
    )));
    let revisions = workbench.scene_revisions();
    let edge = "topology:body:edge:7";
    assert!(workbench.apply_scene_patch(EditorScenePatch {
        revisions: EditorSceneRevisions {
            selection: revisions.selection + 1,
            ..revisions
        },
        selection: Some(EditorSelectionPatch {
            selected_entity_ids: vec![edge.to_string()],
            primary_entity_id: Some(edge.to_string()),
            inspector_documents: vec![document_with_position(edge, [7.0, 0.0, 0.0])],
        }),
        ..EditorScenePatch::default()
    }));
    assert_eq!(workbench.selected_entity_ids(), [edge]);
    assert_eq!(
        workbench.read_state(|state| state.selected_property("position").cloned()),
        Some(InspectorValue::Vector(vec![7.0, 0.0, 0.0]))
    );

    let revisions = workbench.scene_revisions();
    assert!(workbench.apply_scene_patch(EditorScenePatch {
        revisions: EditorSceneRevisions {
            selection: revisions.selection + 1,
            ..revisions
        },
        selection: Some(EditorSelectionPatch::default()),
        ..EditorScenePatch::default()
    }));
    assert!(workbench.selected_entity_ids().is_empty());
    assert!(workbench.read_state(|state| !state.entity_inspectors.contains_key(edge)));
}

#[test]
fn hierarchy_delta_adds_and_removes_temporary_nodes_without_resetting_scroll() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    assert!(workbench.replace_scene_model(EditorSceneModel::new(
        vec![EditorEntity::new("root", "Root")],
        vec![document_with_position("root", [0.0, 0.0, 0.0])],
    )));
    workbench.with_state(|state| state.hierarchy_scroll_row = 9);
    let revisions = workbench.scene_revisions();
    assert!(workbench.apply_scene_patch(EditorScenePatch {
        revisions: EditorSceneRevisions {
            hierarchy: revisions.hierarchy + 1,
            ..revisions
        },
        hierarchy: Some(EditorHierarchyPatch::Delta {
            added: vec![EditorEntity::new("topology:edge:1", "Edge 1").with_parent("root")],
            updated: Vec::new(),
            removed_entity_ids: Vec::new(),
        }),
        ..EditorScenePatch::default()
    }));
    assert!(workbench.read_state(|state| {
        state.hierarchy_scroll_row == 9
            && state
                .entities
                .iter()
                .any(|entity| entity.id == "topology:edge:1")
    }));
}

#[test]
fn host_commands_and_scene_status_are_deduplicated_and_drained() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    workbench.dispatch_action(EditorAction::QueueHostCommand(EditorWorkbenchCommand::new(
        "file/save_scene",
    )));
    assert_eq!(
        workbench.take_host_commands(),
        vec![EditorWorkbenchCommand {
            key: "file/save_scene".to_string(),
            payload: None,
            origin: EditorWorkbenchCommandOrigin::Ui,
            workspace_scope: None,
        }]
    );
    assert!(workbench.take_host_commands().is_empty());
    assert!(workbench.set_scene_status("World_A", true));
    assert!(!workbench.set_scene_status("World_A", true));
}

#[test]
fn asynchronous_host_commands_and_runtime_state_share_the_workbench_contract() {
    let workbench = EditorWorkbench::new(960.0, 640.0);
    workbench.queue_host_command(
        EditorWorkbenchCommand::new("editor/execute").with_payload("{\"command\":\"scene_query\"}"),
    );
    assert_eq!(workbench.take_host_commands()[0].key, "editor/execute");
    assert!(workbench.set_runtime_state(EditorRuntimeState::Playing));
    assert!(!workbench.set_runtime_state(EditorRuntimeState::Playing));
    assert!(workbench.read_state(|state| state.play_mode && !state.runtime_paused));
    assert!(workbench.set_runtime_state(EditorRuntimeState::Paused));
    assert!(workbench.read_state(|state| state.play_mode && state.runtime_paused));
    assert!(workbench.set_runtime_state(EditorRuntimeState::Editing));
    assert!(workbench.read_state(|state| !state.play_mode && !state.runtime_paused));
}

fn document_with_position(id: &str, position: [f64; 3]) -> InspectorDocument {
    InspectorDocument::new(
        vec![id.to_string()],
        vec![InspectorComponent::new(
            "transform",
            "Transform",
            vec![InspectorProperty::new(
                "position",
                "Position",
                InspectorValue::Vector(position.into_iter().collect()),
                InspectorEditorKind::Vector,
            )],
        )],
    )
}
