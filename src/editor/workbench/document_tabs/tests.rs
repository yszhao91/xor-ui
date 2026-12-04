use super::*;
use crate::{Component, TerminalRequest, UiRuntime};
fn workbench() -> EditorWorkbench {
    let mut w = EditorWorkbench::new_with_profile(
        1440.,
        900.,
        EditorWorkbenchProfile {
            compact_shell: true,
            terminal_enabled: true,
            sidebar_panel_keys: &["hierarchy", "tools", "project", "ai_assistant"],
            layout: EditorWorkbenchLayoutProfile {
                sidebar_function_tabs: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    w.enable_project_browser("Mixed");
    w.update_transform(&Transform2D::identity());
    w
}
fn model(active: &str) -> EditorSceneDocumentModel {
    EditorSceneDocumentModel {
        active_id: active.into(),
        documents: vec![
            EditorSceneDocument::new("level", "不能拿内部标题代替文件名", "Assets/Main.xs", false),
            EditorSceneDocument::new("part", "默认场景", "Assets/Part.xm", true),
        ],
        ..Default::default()
    }
}
#[test]
fn heterogeneous_files_share_one_dock_row_with_independent_identity_and_content_route() {
    let mut w = workbench();
    w.set_scene_documents(model("part"));
    w.layout();
    w.open_text_document("README.md", "# mixed".into());
    w.layout();
    let group = w.dock_layout.panel_for_tab("text:README.md").unwrap();
    for key in ["document:level", "document:part"] {
        assert_eq!(
            w.dock_layout.panel_for_tab(key).as_deref(),
            Some(group.as_str())
        );
    }
    let tabs = w.dock_layout.panel_tab_keys(&group).unwrap();
    assert_eq!(tabs.len(), 3);
    assert!(!tabs.iter().any(|key| key == "scene"));
    assert!(
        w.all_panels()
            .iter()
            .any(|tab| tab.key == "document:part" && tab.label == "Part.xm ●")
    );
    w.activate_panel_tab("document:part");
    assert!(w.visible_tab_keys().contains(&"document:part".into()));
    assert!(w.visible_panel_keys().contains(&"scene".into()));
    assert!(
        w.dock_layout.take_tab_by_key("scene").is_none(),
        "内容入口不能删除某个真实文件"
    );
    assert!(w.dock_layout.contains_tab_key("document:part"));
}

#[test]
fn arbitrary_resources_use_the_file_group_without_text_or_domain_author_and_follow_file_transactions()
 {
    let mut w = workbench();
    w.set_scene_documents(model("part"));
    w.layout();
    w.open_text_document("notes.md", "draft".into());
    let group = w.dock_layout.panel_for_tab("text:notes.md");
    w.open_resource_document("Media/image.png", 4096);
    w.open_resource_document("Media/audio.wav", 8192);
    w.open_resource_document("Media/unknown.bin", 3);
    for key in [
        "resource:Media/image.png",
        "resource:Media/audio.wav",
        "resource:Media/unknown.bin",
    ] {
        assert_eq!(w.dock_layout.panel_for_tab(key), group);
    }
    assert!(!w.visible_panel_keys().contains(&"scene".into()));
    assert_eq!(w.resource_document_metadata(0, 2).len(), 2);
    assert!(
        w.resource_document_metadata(0, 8)
            .iter()
            .all(|d| !d.modified)
    );
    w.resource_document_path_changed("Media", Some("Resources"));
    assert!(
        w.dock_layout
            .contains_tab_key("resource:Resources/unknown.bin")
    );
    w.resource_document_path_changed("Resources", None);
    assert!(w.resource_document_metadata(0, 8).is_empty());
    assert_eq!(w.text_document_snapshot("notes.md").unwrap().0, "draft");
}
#[test]
fn switching_file_context_preserves_sidebar_membership_selection_and_split_ratios() {
    let mut w = workbench();
    let before = serde_json::to_value(w.dock_layout_snapshot()).unwrap();
    for context in [true, false, true, false] {
        w.synchronize_project_document_shell(context);
    }
    assert_eq!(
        before,
        serde_json::to_value(w.dock_layout_snapshot()).unwrap()
    );
    assert_eq!(
        w.view_region("ai_assistant"),
        workspace::view_regions::ViewRegion::SecondarySidebar
    );
    assert_eq!(
        w.view_region("inspector"),
        workspace::view_regions::ViewRegion::SecondarySidebar
    );
}
#[test]
fn dirty_file_header_close_keeps_tab_and_routes_to_original_author_confirmation() {
    let mut w = workbench();
    w.set_scene_documents(model("part"));
    w.layout();
    let group = w.dock_layout.panel_for_tab("document:part").unwrap();
    let keys = w.dock_layout.panel_tab_keys(&group).unwrap();
    let index = keys.iter().position(|key| key == "document:part").unwrap();
    let rect = w.dock_layout.panel_tab_close_rect(&group, index).unwrap();
    let mut runtime = UiRuntime::new(w);
    runtime.dispatch_event(&UiEvent::pointer_down(Point::new(rect.x + 3., rect.y + 3.)));
    let w = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let commands = w.take_host_commands();
    assert!(
        commands.iter().any(|c| c.key == "document/close"
            && c.payload.as_deref().is_some_and(|p| p.contains("part")))
    );
    assert!(w.dock_layout.contains_tab_key("document:part"));
}
#[test]
fn first_visible_terminal_requests_start_once_and_user_stop_is_not_undone_by_redraw() {
    let w = workbench();
    let handle = w.terminal_handle();
    handle.take_requests();
    w.ensure_visible_terminal_started();
    assert_ne!(handle.connection_status().1, t("terminal.idle"));
    assert_eq!(
        handle
            .take_requests()
            .iter()
            .filter(|r| matches!(r, TerminalRequest::Start))
            .count(),
        1
    );
    handle.request_stop();
    assert!(
        handle
            .take_requests()
            .iter()
            .any(|r| matches!(r, TerminalRequest::Stop))
    );
    w.ensure_visible_terminal_started();
    assert!(handle.take_requests().is_empty());
}
#[test]
fn restored_ownerless_domain_tabs_do_not_block_the_next_file_open() {
    let mut w = workbench();
    w.dock_layout.root = Some(DockNode::new_panel(
        "scene".into(),
        DockPanelTab::new("document:old", "old.xm"),
    ));
    w.prune_unowned_file_views();
    assert!(w.all_panels().iter().any(|tab| tab.key == "scene"));
    assert!(!w.dock_layout.contains_tab_key("document:old"));
    let editor = w.dock_layout.panel_for_tab("scene").unwrap();
    let panel = w.dock_layout.panel(&editor).unwrap();
    assert_eq!(
        panel.container,
        &workspace::containers::metadata(workspace::view_regions::ViewRegion::Editor,)
    );
    assert!(w.dock_layout.is_panel_visible(&editor));
    assert_eq!(w.all_panels().len(), 1, "失效文件不留伪正文或额外容器");
    w.set_scene_documents(model("part"));
    w.layout();
    assert!(w.dock_layout.contains_tab_key("document:part"));
    assert_eq!(w.dock_layout.panel_for_tab("document:part"), Some(editor));
    assert_eq!(w.all_panels().len(), 2, "两个真实作者共用原编辑容器");
}
#[test]
fn missing_builtin_icons_and_domain_panel_icons_use_the_same_audited_registry() {
    let mut w = workbench();
    w.show_panel_raw("inspector");
    for key in ["explorer", "inspector", "ai_assistant"] {
        let tab = w
            .all_panels()
            .into_iter()
            .find(|tab| tab.key == key)
            .unwrap();
        assert_eq!(
            tab.icon.as_deref(),
            EditorWorkbench::dock_panel_icon(key).map(|i| i.key())
        );
    }
    let before = serde_json::to_value(w.dock_layout_snapshot()).unwrap();
    for (id, icon) in [
        ("domain.relations", crate::SemanticIcon::Relations),
        ("domain.tasks", crate::SemanticIcon::Tasks),
        ("domain.exchange", crate::SemanticIcon::FileExchange),
    ] {
        assert!(w.register_host_panel_deferred(
            EditorPanelDescriptor {
                id: id.into(),
                label: id.into(),
                category: "test".into(),
                allow_close: true,
                allow_detach: true
            },
            "inspector",
            crate::DockDirection::Center
        ));
        w.set_host_panel_icon(id, icon);
    }
    assert_eq!(
        before,
        serde_json::to_value(w.dock_layout_snapshot()).unwrap()
    );
    w.show_panel_raw("domain.exchange");
    w.synchronize_menu_model();
    let window = w
        .menu
        .items
        .iter()
        .find(|item| item.key == "window")
        .unwrap();
    assert_eq!(
        window
            .children
            .iter()
            .find(|item| item.key == "window/show/domain.exchange")
            .unwrap()
            .icon,
        Some(crate::SemanticIcon::FileExchange)
    );
    assert_eq!(
        w.all_panels()
            .iter()
            .find(|t| t.key == "domain.exchange")
            .unwrap()
            .icon
            .as_deref(),
        Some(crate::SemanticIcon::FileExchange.key())
    );
}
