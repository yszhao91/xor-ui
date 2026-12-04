use super::*;
use crate::UiRuntime;
fn page() -> EditorProjectDirectoryPage {
    EditorProjectDirectoryPage {
        path: "".into(),
        offset: 0,
        total: 2,
        next_offset: None,
        entries: vec![
            EditorProjectEntry {
                path: "设计".into(),
                name: "设计".into(),
                directory: true,
                byte_len: 0,
            },
            EditorProjectEntry {
                path: "notes.unknown".into(),
                name: "notes.unknown".into(),
                directory: false,
                byte_len: 5,
            },
        ],
    }
}
#[test]
fn resource_tool_page_shares_the_project_directory_without_changing_object_selection() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    let selected = workbench.selected_entity_ids();
    workbench.enable_project_browser("Mixed");
    workbench.publish_project_directory(page());
    workbench.open_resource_browser("");
    assert_eq!(
        workbench.dock_layout.panel_for_tab("project"),
        workbench.dock_layout.panel_for_tab("explorer")
    );
    assert_ne!(
        workbench.dock_layout.panel_for_tab("project"),
        workbench.dock_layout.panel_for_tab("scene")
    );
    assert_eq!(workbench.selected_entity_ids(), selected);
    assert!(workbench.read_state(|s| {
        s.project_browser.pages[""]
            .entries
            .iter()
            .any(|e| e.path == "notes.unknown")
    }));
    assert!(!workbench.dock_layout.contains_tab_key("hierarchy"));
    workbench.with_state(|s| {
        s.project_browser.selected = Some("notes.unknown".into());
        s.project_browser.error = Some("previous file".into());
    });
    workbench.open_resource_browser("设计");
    assert!(
        workbench.read_state(
            |s| s.project_browser.selected.is_none() && s.project_browser.error.is_none()
        )
    );
    assert_eq!(workbench.selected_entity_ids(), selected);
}
#[test]
fn explorer_pointer_selects_file_identity_and_does_not_emit_entity_commands() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    workbench.enable_project_browser("Mixed");
    workbench.publish_project_directory(page());
    workbench.update_transform(&Transform2D::identity());
    let rect = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(key, _)| key == "explorer")
        .unwrap()
        .1;
    let body = rendering::body_rect(EditorWorkbench::dock_content_rect(rect), false);
    let point = Point::new(body.x + 70.0, body.y + 33.0);
    let mut runtime = UiRuntime::new(workbench);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_up(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert_eq!(
        workbench
            .read_state(|s| s.project_browser.selected.clone())
            .as_deref(),
        Some("notes.unknown")
    );
    assert!(workbench.take_host_commands().is_empty());
}

#[test]
fn empty_host_model_removes_previous_object_and_inspector_selection() {
    let workbench = EditorWorkbench::new(1200.0, 800.0);
    assert!(workbench.replace_scene_model(EditorSceneModel::new(Vec::new(), Vec::new())));
    assert!(workbench.selected_entity_ids().is_empty());
    assert!(workbench.selected_entity_id().is_empty());
    workbench.with_state(|s| {
        assert!(s.entities.is_empty());
        assert!(s.entity_inspectors.is_empty());
        let _ = s.selected_inspector_mut();
    });
}

#[test]
fn browser_preview_reuses_original_asset_identity_without_changing_entity_selection() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    let selected = workbench.selected_entity_ids();
    workbench.enable_project_browser("Mixed");
    let mut asset = EditorAsset::new(
        "original-id",
        "Box",
        EditorAssetKind::Model,
        "Shared/Box.glb",
    );
    asset.source_path = "D:/Mixed/Shared/Box.glb".into();
    asset.status = EditorAssetStatus::Ready;
    workbench.replace_asset_model(EditorAssetModel::new("D:/Mixed", vec![asset]));
    workbench.open_resource_browser("");
    workbench.with_state(|s| s.project_browser.selected = Some("Shared/Box.glb".into()));
    assert!(
        workbench
            .requested_asset_preview_ids()
            .contains(&"original-id".into())
    );
    assert_eq!(workbench.selected_entity_ids(), selected);
}

#[test]
fn native_click_sequence_and_keyboard_enter_open_resource_directory() {
    for keyboard in [false, true] {
        let mut workbench = EditorWorkbench::new(1200.0, 800.0);
        workbench.enable_project_browser("Mixed");
        workbench.publish_project_directory(page());
        workbench.open_resource_browser("");
        workbench.update_transform(&Transform2D::identity());
        let rect = workbench
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find(|(key, _)| key == "project")
            .unwrap()
            .1;
        let body = rendering::body_rect(EditorWorkbench::dock_content_rect(rect), true);
        let point = Point::new(body.x + 70.0, body.y + 11.0);
        let mut runtime = UiRuntime::new(workbench);
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        runtime.dispatch_event(&UiEvent::pointer_click(point));
        if keyboard {
            runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));
        } else {
            runtime.dispatch_event(&UiEvent::pointer_down(point));
            runtime.dispatch_event(&UiEvent::pointer_click(point));
        }
        let workbench = runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .unwrap();
        let commands = workbench.take_host_commands();
        assert!(
            commands
                .iter()
                .any(|command| command.key == "project/browse"),
            "keyboard={keyboard}, selected={:?}, commands={commands:?}",
            workbench.read_state(|s| s.project_browser.selected.clone())
        );
    }
}

#[path = "mutation_refresh_tests.rs"]
mod mutation_refresh;

#[path = "tests/file_tooltip.rs"]
mod file_tooltip;
