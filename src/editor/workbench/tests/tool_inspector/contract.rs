//! 作用域原子准入、真实选区及模态回执身份。
use super::*;

#[test]
fn tool_mounts_with_empty_or_nonempty_selection_without_entity_registration() {
    let w = reference_workbench(1200.0, 760.0);
    for selected in [vec![], vec!["player"], vec!["player", "main_camera"]] {
        assert!(mount(&w, &selected, Some(document("doc/1/1"))));
        assert_eq!(w.selected_entity_ids(), selected);
        w.read_state(|s| {
            assert!(s.has_inspector_content());
            assert!(!s.inspector_component_action_enabled());
            assert_eq!(s.entity_inspectors.len(), s.entities.len());
            assert!(matches!(
                s.selected_inspector().session().document().scope,
                InspectorDocumentScope::Tool { .. }
            ));
            assert_eq!(
                s.selected_property("length"),
                Some(&InspectorValue::Number(2.0))
            );
        });
    }
    assert!(mount(&w, &[], None));
    w.read_state(|s| {
        assert!(!s.has_inspector_content());
        assert!(s.tool_inspector.is_none());
        assert!(s.selected_property("length").is_none());
    });
    let empty = EditorWorkbench::new(1200.0, 760.0);
    assert!(empty.replace_scene_model(EditorSceneModel::new(vec![], vec![document("empty/1")])));
    assert!(empty.selected_entity_ids().is_empty());
    assert!(empty.read_state(|s| s.entities.is_empty() && s.has_inspector_content()));
    assert!(empty.replace_scene_model(EditorSceneModel::new(vec![], vec![])));
    assert!(!empty.read_state(|s| s.has_inspector_content()));
}

#[test]
fn invalid_or_conflicting_tool_documents_reject_entire_patch_before_hierarchy_mutation() {
    let w = reference_workbench(1200.0, 760.0);
    assert!(mount(&w, &["player"], Some(document("original/1"))));
    let before = w.read_state(|s| s.selected_inspector().session().document().clone());
    let revisions = w.scene_revisions();
    let mut duplicate_property = document("bad/2");
    let property = duplicate_property.components[0].properties[0].clone();
    duplicate_property.components[0].properties.push(property);
    for docs in [
        vec![document("a/2"), document("b/2")],
        vec![document(" ")],
        vec![duplicate_property],
    ] {
        assert!(!w.apply_scene_patch(EditorScenePatch {
            revisions: EditorSceneRevisions {
                hierarchy: revisions.hierarchy + 1,
                selection: revisions.selection + 1,
                ..revisions
            },
            hierarchy: Some(EditorHierarchyPatch::Delta {
                added: vec![EditorEntity::new("must-not-add", "无效")],
                updated: vec![],
                removed_entity_ids: vec![]
            }),
            selection: Some(EditorSelectionPatch {
                selected_entity_ids: vec!["player".into()],
                primary_entity_id: Some("player".into()),
                inspector_documents: docs
            }),
            ..Default::default()
        }));
        assert_eq!(w.scene_revisions(), revisions);
        assert_eq!(
            w.read_state(|s| s.selected_inspector().session().document().clone()),
            before
        );
        assert!(!w.read_state(|s| s.entities.iter().any(|e| e.id == "must-not-add")));
    }
    assert!(!w.apply_scene_patch(EditorScenePatch {
        revisions: EditorSceneRevisions {
            documents: revisions.documents + 1,
            selection: revisions.selection + 1,
            ..revisions
        },
        inspector_documents: Some(EditorInspectorDocumentsPatch {
            upsert: vec![document("upsert/2")],
            ..Default::default()
        }),
        selection: Some(EditorSelectionPatch {
            inspector_documents: vec![document("selection/2")],
            ..Default::default()
        }),
        ..Default::default()
    }));
    assert_eq!(w.scene_revisions(), revisions);
    assert_eq!(
        w.read_state(|s| s.selected_inspector().session().document().clone()),
        before
    );
}

#[test]
fn stale_tool_patch_and_old_modal_asset_receipt_cannot_write_new_tool() {
    let mut w = reference_workbench(1200.0, 760.0);
    assert!(mount(&w, &[], Some(document("doc/1/1"))));
    let request = AssetPickerRequest {
        scope: document("doc/1/1").scope,
        selected_entity_ids: vec![],
        component_id: "tool".into(),
        property_id: "material".into(),
        current: AssetReference::empty("Material"),
        anchor: Rect::new(900.0, 200.0, 200.0, 28.0),
    };
    assert!(w.open_asset_picker_request(&request));
    let stale_revisions = w.scene_revisions();
    assert!(mount(&w, &[], Some(document("doc/2/1"))));
    assert!(!w.apply_scene_patch(EditorScenePatch {
        revisions: stale_revisions,
        selection: Some(EditorSelectionPatch {
            inspector_documents: vec![document("doc/1/1")],
            ..Default::default()
        }),
        ..Default::default()
    }));
    let before = w.read_state(|s| s.selected_inspector().session().document().clone());
    let root = w.read_state(|s| s.asset_root_path.clone());
    assert!(!w.open_asset_picker_request(&request));
    assert!(!w.commit_asset_picker_result(
        &request,
        &root,
        AssetPickerResult::Selected("weapon_material".into())
    ));
    assert_eq!(
        w.read_state(|s| s.selected_inspector().session().document().clone()),
        before
    );
    assert!(w.take_inspector_update().is_none());
}

#[test]
fn empty_replace_and_delta_clear_real_scene_without_requiring_a_tool() {
    for delta in [false, true] {
        let w = reference_workbench(1200.0, 760.0);
        let mut transient = document("unused");
        transient.scope = InspectorDocumentScope::Selection;
        transient.selected_entity_ids = vec!["topology:body:edge:7".into()];
        assert!(mount(&w, &["topology:body:edge:7"], Some(transient)));
        assert!(w.read_state(|s| s.entity_inspectors.len() > s.entities.len()));
        let revisions = w.scene_revisions();
        let removed = w.read_state(|s| s.entities.iter().map(|e| e.id.clone()).collect());
        w.request_inspector_property_edit("position");
        assert!(w.apply_scene_patch(EditorScenePatch {
            revisions: EditorSceneRevisions {
                hierarchy: revisions.hierarchy + 1,
                ..revisions
            },
            hierarchy: Some(if delta {
                EditorHierarchyPatch::Delta {
                    added: vec![],
                    updated: vec![],
                    removed_entity_ids: removed,
                }
            } else {
                EditorHierarchyPatch::Replace(vec![])
            }),
            ..Default::default()
        }));
        assert!(w.selected_entity_ids().is_empty());
        assert!(w.selected_entity_id().is_empty());
        w.read_state(|s| {
            assert!(
                s.entities.is_empty()
                    && s.entity_inspectors.is_empty()
                    && s.expanded_entity_ids.is_empty()
            );
            assert!(!s.has_inspector_content());
            assert!(s.inspector_edit_request.is_none());
        });
        assert!(w.take_inspector_update().is_none());
    }
}

#[test]
fn zero_entity_first_patch_mounts_tool_and_full_model_rejects_dangling_documents() {
    let w = EditorWorkbench::new(1200.0, 760.0);
    let revisions = w.scene_revisions();
    assert!(w.apply_scene_patch(EditorScenePatch {
        revisions: EditorSceneRevisions {
            hierarchy: revisions.hierarchy + 1,
            selection: revisions.selection + 1,
            ..revisions
        },
        hierarchy: Some(EditorHierarchyPatch::Replace(vec![])),
        selection: Some(EditorSelectionPatch {
            inspector_documents: vec![document("new/1/1")],
            ..Default::default()
        }),
        ..Default::default()
    }));
    assert!(w.read_state(|s| s.entities.is_empty()
        && s.entity_inspectors.is_empty()
        && s.has_inspector_content()));
    assert!(w.selected_entity_ids().is_empty());
    let before = w.read_state(|s| s.selected_inspector().session().document().clone());
    let mut invalid = document("bad");
    invalid.scope = InspectorDocumentScope::Selection;
    assert!(!w.replace_scene_model(EditorSceneModel::new(vec![], vec![invalid.clone()])));
    invalid.selected_entity_ids = vec!["unknown".into()];
    assert!(!w.replace_scene_model(
        EditorSceneModel::new(vec![], vec![invalid.clone()]).selected(["unknown"])
    ));
    assert!(!w.replace_scene_model(EditorSceneModel::new(
        vec![EditorEntity::new("body", "主体")],
        vec![invalid]
    )));
    assert!(!w.replace_scene_model(EditorSceneModel::new(
        vec![
            EditorEntity::new("body", "主体"),
            EditorEntity::new("body", "重复")
        ],
        vec![]
    )));
    assert_eq!(
        w.read_state(|s| s.selected_inspector().session().document().clone()),
        before
    );
    // 真正子对象仍可由非空场景及本次专属Selection文档共同签发。
    let mut topology = document("unused");
    topology.scope = InspectorDocumentScope::Selection;
    topology.selected_entity_ids = vec!["topology:body:edge:7".into()];
    assert!(
        w.replace_scene_model(
            EditorSceneModel::new(vec![EditorEntity::new("body", "主体")], vec![topology])
                .selected(["topology:body:edge:7"])
        )
    );
    assert_eq!(w.selected_entity_ids(), ["topology:body:edge:7"]);
}

#[test]
fn tool_replacement_retires_unpublished_original_actions_and_edit_requests() {
    let w = reference_workbench(1200.0, 760.0);
    assert!(mount(&w, &["player"], Some(document("old/1"))));
    w.with_state(|s| {
        assert!(s.selected_inspector_mut().assign_value(
            "tool",
            "length",
            InspectorValue::Number(9.0)
        ));
        s.mark_inspector_update("old-scope-command");
    });
    assert!(w.request_inspector_property_edit("length"));
    assert!(mount(&w, &["player"], Some(document("new/1"))));
    assert!(w.take_inspector_update().is_none());
    w.read_state(|s| {
        assert!(s.inspector_edit_request.is_none());
        assert!(s.inspector_operation.is_none());
        assert_eq!(
            s.selected_property("length"),
            Some(&InspectorValue::Number(2.0))
        );
    });
}
