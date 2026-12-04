//! 真实UiRuntime的Select/内联编辑、作用域换代与旧焦点负控。
use super::*;

#[test]
fn tool_select_runtime_receipt_reports_actual_selection_and_independent_scope() {
    for (selected, zero_entities) in [(vec![], false), (vec!["player"], false), (vec![], true)] {
        let mut w = if zero_entities {
            EditorWorkbench::new(1200.0, 760.0)
        } else {
            reference_workbench(1200.0, 760.0)
        };
        if zero_entities {
            let revisions = w.scene_revisions();
            assert!(w.apply_scene_patch(EditorScenePatch {
                revisions: EditorSceneRevisions {
                    hierarchy: revisions.hierarchy + 1,
                    ..revisions
                },
                hierarchy: Some(EditorHierarchyPatch::Replace(vec![])),
                ..Default::default()
            }));
        }
        assert!(mount(&w, &selected, Some(document("doc/4/2"))));
        if zero_entities {
            assert!(w.read_state(|s| s.entities.is_empty() && s.entity_inspectors.is_empty()));
        }
        w.update_transform(&Transform2D::identity());
        w.layout();
        let point = field(&mut w, "plane");
        let mut runtime = UiRuntime::new(w);
        assert!(
            runtime
                .dispatch_event(&UiEvent::pointer_click(point))
                .consumed
        );
        assert!(
            workbench(&mut runtime).read_state(|s| s.selected_inspector().property_popup_is_open())
        );
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Down));
        assert!(
            runtime
                .dispatch_event(&UiEvent::key_down(KeyCode::Enter))
                .consumed
        );
        let update = workbench(&mut runtime)
            .take_inspector_update()
            .expect("真实Select操作必须产生Tool回执");
        assert_eq!(update.selected_entity_ids, selected);
        assert_eq!(update.documents.len(), 1);
        assert_eq!(update.documents[0].scope, document("doc/4/2").scope);
        assert!(update.documents[0].selected_entity_ids.is_empty());
        assert_eq!(
            update.documents[0].property("tool", "plane").unwrap().value,
            InspectorValue::Select {
                selected: "YZ".into(),
                options: vec!["XY".into(), "YZ".into(), "ZX".into()]
            }
        );
        assert!(workbench(&mut runtime).take_inspector_update().is_none());
        assert!(workbench(&mut runtime).take_host_commands().is_empty());
    }
}

#[test]
fn runtime_scope_change_closes_old_asset_modal_before_it_can_receive_input() {
    let mut w = reference_workbench(1200.0, 760.0);
    assert!(mount(&w, &[], Some(document("doc/old"))));
    let request = AssetPickerRequest {
        scope: document("doc/old").scope,
        selected_entity_ids: vec![],
        component_id: "tool".into(),
        property_id: "material".into(),
        current: AssetReference::empty("Material"),
        anchor: Rect::new(900.0, 200.0, 200.0, 28.0),
    };
    assert!(w.open_asset_picker_request(&request));
    w.update_transform(&Transform2D::identity());
    w.layout();
    let mut runtime = UiRuntime::new(w);
    runtime.synchronize();
    assert!(workbench(&mut runtime).asset_picker.is_open());
    assert!(mount(
        workbench(&mut runtime),
        &[],
        Some(document("doc/new"))
    ));
    runtime.synchronize();
    assert!(!workbench(&mut runtime).asset_picker.is_open());
    assert!(workbench(&mut runtime).asset_picker_binding.is_none());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(workbench(&mut runtime).take_inspector_update().is_none());
    assert_eq!(
        workbench(&mut runtime).read_state(|s| s
            .selected_inspector()
            .session()
            .document()
            .scope
            .clone()),
        document("doc/new").scope
    );
}

#[test]
fn tool_scope_replacement_drops_old_draft_focus_and_pending_update() {
    let mut w = reference_workbench(1200.0, 760.0);
    assert!(mount(&w, &["player"], Some(document("doc/1/1"))));
    w.update_transform(&Transform2D::identity());
    w.layout();
    let point = field(&mut w, "length");
    let mut runtime = UiRuntime::new(w);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert!(workbench(&mut runtime).read_state(|s| s.selected_inspector().text_input_is_active()));
    let old_focus = runtime.focused().expect("原内联Input必须真实获得焦点");
    runtime.dispatch_event(&control_a());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("19")));
    // 同一权威Tool快照是幂等刷新，不丢光标/草稿。
    assert!(mount(
        workbench(&mut runtime),
        &["player"],
        Some(document("doc/1/1"))
    ));
    runtime.synchronize();
    assert_eq!(runtime.focused(), Some(old_focus));
    assert!(workbench(&mut runtime).read_state(|s| s.selected_inspector().text_input_is_active()));
    assert!(mount(
        workbench(&mut runtime),
        &["player"],
        Some(document("doc/2/1"))
    ));
    runtime.synchronize();
    assert_ne!(runtime.focused(), Some(old_focus));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("77")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert_eq!(
        workbench(&mut runtime).read_state(|s| s.selected_property("length").cloned()),
        Some(InspectorValue::Number(2.0))
    );
    assert!(workbench(&mut runtime).take_inspector_update().is_none());
    // 只给新作用域重新点击输入后才准入；原输入树仍可提交。
    let point = field(workbench(&mut runtime), "length");
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    runtime.dispatch_event(&control_a());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("3.5")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    let update = workbench(&mut runtime).take_inspector_update().unwrap();
    assert_eq!(update.documents[0].scope, document("doc/2/1").scope);
    assert_eq!(
        update.documents[0]
            .property("tool", "length")
            .unwrap()
            .value,
        InspectorValue::Number(3.5)
    );
    assert_eq!(update.selected_entity_ids, ["player"]);
    assert!(mount(workbench(&mut runtime), &[], None));
    runtime.synchronize();
    assert!(!workbench(&mut runtime).read_state(|s| s.has_inspector_content()));
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("8")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(workbench(&mut runtime).take_inspector_update().is_none());
}

#[test]
fn empty_hierarchy_delta_retires_transient_inspector_runtime_focus_and_draft() {
    let mut w = reference_workbench(1200.0, 760.0);
    let mut transient = document("unused");
    transient.scope = InspectorDocumentScope::Selection;
    transient.selected_entity_ids = vec!["topology:body:edge:7".into()];
    assert!(mount(&w, &["topology:body:edge:7"], Some(transient)));
    w.update_transform(&Transform2D::identity());
    w.layout();
    let point = field(&mut w, "length");
    let mut runtime = UiRuntime::new(w);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let old_focus = runtime.focused().expect("旧瞬态原Input必须真实获焦");
    assert!(workbench(&mut runtime).read_state(|s| s.selected_inspector().text_input_is_active()));
    runtime.dispatch_event(&control_a());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("19")));
    let w = workbench(&mut runtime);
    let revisions = w.scene_revisions();
    let removed = w.read_state(|s| s.entities.iter().map(|e| e.id.clone()).collect());
    assert!(w.apply_scene_patch(EditorScenePatch {
        revisions: EditorSceneRevisions {
            hierarchy: revisions.hierarchy + 1,
            ..revisions
        },
        hierarchy: Some(EditorHierarchyPatch::Delta {
            added: vec![],
            updated: vec![],
            removed_entity_ids: removed
        }),
        ..Default::default()
    }));
    runtime.synchronize();
    assert_ne!(runtime.focused(), Some(old_focus));
    assert!(workbench(&mut runtime).read_state(|s| s.entities.is_empty()
        && s.entity_inspectors.is_empty()
        && !s.has_inspector_content()));
    assert!(workbench(&mut runtime).selected_entity_ids().is_empty());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("7")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(workbench(&mut runtime).take_inspector_update().is_none());
}

#[test]
fn normalized_selection_preserves_tool_draft_but_primary_change_retires_old_input() {
    let mut w = reference_workbench(1200.0, 760.0);
    let mut tool = document("primary/1");
    tool.selected_entity_ids = vec!["player".into(), "main_camera".into()];
    assert!(mount(&w, &["player", "main_camera"], Some(tool)));
    w.update_transform(&Transform2D::identity());
    w.layout();
    let point = field(&mut w, "length");
    let mut runtime = UiRuntime::new(w);
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let old_focus = runtime.focused().expect("原Tool内联Input必须真实获焦");
    assert!(workbench(&mut runtime).read_state(|s| s.selected_inspector().text_input_is_active()));
    runtime.dispatch_event(&control_a());
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("19")));
    // 调用方换输入次序，但最终选区和primary完全相同；不能误丢合法草稿。
    assert!(
        !workbench(&mut runtime).set_selected_entity_ids(["main_camera", "player"], "main_camera")
    );
    runtime.synchronize();
    assert_eq!(runtime.focused(), Some(old_focus));
    assert!(workbench(&mut runtime).read_state(
        |s| s.tool_inspector.is_some() && s.selected_inspector().text_input_is_active()
    ));
    assert_eq!(
        workbench(&mut runtime).selected_entity_ids(),
        ["player", "main_camera"]
    );
    assert_eq!(
        workbench(&mut runtime).read_state(|s| s
            .selected_inspector()
            .session()
            .document()
            .selected_entity_ids
            .clone()),
        ["player", "main_camera"]
    );
    // 输入集合没变却更换primary，最终有序选区变化，必须退休旧工具输入。
    assert!(workbench(&mut runtime).set_selected_entity_ids(["player", "main_camera"], "player"));
    runtime.synchronize();
    assert_ne!(runtime.focused(), Some(old_focus));
    assert_eq!(
        workbench(&mut runtime).selected_entity_ids(),
        ["main_camera", "player"]
    );
    assert!(
        workbench(&mut runtime)
            .read_state(|s| s.tool_inspector.is_none() && s.selected_property("length").is_none())
    );
    runtime.dispatch_event(&UiEvent::Text(crate::TextEvent::new("7")));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
    assert!(workbench(&mut runtime).take_inspector_update().is_none());
}
