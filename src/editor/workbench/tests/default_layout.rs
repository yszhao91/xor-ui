//! 新默认树、窄窗口边界与既有用户布局的独立合同。
use super::{fixture::*, *};

#[test]
fn default_layout_keeps_positive_panels_and_inspector_width_at_window_boundaries() {
    for width in [320.0, 640.0, 759.0, 760.0, 800.0, 1280.0, 1920.0] {
        let mut workbench = EditorWorkbench::new(width, 600.0);
        workbench.layout();
        for (key, rect) in workbench.dock_layout.get_panel_rects() {
            assert!(
                rect.width > 0.0 && rect.height > 0.0,
                "{width}: {key} {rect:?}"
            );
            assert_rect_within(&key, workbench.dock_layout.bounds, rect);
        }
        if width >= 760.0 {
            let inspector = workbench.dock_layout.panel_rect("inspector").unwrap();
            assert!(
                (287.99..=336.01).contains(&inspector.width),
                "{width}: {inspector:?}"
            );
            let scene = workbench.dock_layout.panel_rect("scene").unwrap();
            assert!(scene.width >= 320.0, "{width}: {scene:?}");
        }
    }
}

#[test]
fn restored_user_tree_retires_legacy_game_and_preserves_scene_on_resize() {
    let mut workbench = EditorWorkbench::new(800.0, 600.0);
    workbench.reattach_panel(DockPanelTab::new("game", "游戏"));
    workbench.activate_panel_tab("game");
    let scene_instance = workbench
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == "scene")
        .unwrap()
        .instance_id();
    let mut user_tree = workbench.dock_layout_snapshot().unwrap();
    if let DockNode::Split { ratio, .. } = &mut user_tree {
        *ratio = 0.72;
    }
    workbench.restore_dock_layout(user_tree).unwrap();
    let encoded = serde_json::to_value(workbench.dock_layout_snapshot()).unwrap();
    workbench.set_size(1440.0, 900.0);
    assert!(!workbench.dock_layout.contains_tab_key("game"));
    assert_eq!(
        encoded,
        serde_json::to_value(workbench.dock_layout_snapshot()).unwrap()
    );
    assert!(
        workbench
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, _)| key == "scene")
    );
    workbench.reset_dock_layout();
    assert!(
        workbench
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, _)| key == "scene")
    );
    assert!(
        !workbench
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, _)| key == "game")
    );
    assert_eq!(
        workbench
            .all_panels()
            .into_iter()
            .find(|tab| tab.key == "scene")
            .unwrap()
            .instance_id(),
        scene_instance
    );
    let ratio = workbench.dock_layout.split_ratio("center").unwrap();
    assert!(ratio <= EditorWorkbenchLayoutProfile::default().scene_ratio && ratio >= 0.60);
    assert_eq!(
        workbench.dock_layout.panel_tab_keys("project").unwrap(),
        ["project", "console", "output_log", "ai_assistant"]
    );
}

#[test]
fn product_profile_keeps_project_absent_and_bottom_closed_without_overriding_scene_ratio() {
    let profile = EditorWorkbenchProfile {
        layout: EditorWorkbenchLayoutProfile {
            show_project_panel: false,
            show_ai_panel: false,
            start_bottom_panel_open: false,
            scene_ratio: 0.94,
            narrow_scene_ratio: 0.72,
            ..Default::default()
        },
        ..Default::default()
    };
    for width in [640.0, 1440.0] {
        let mut workbench = EditorWorkbench::new_with_profile(width, 900.0, profile);
        assert!(!workbench.all_panels().iter().any(|tab| matches!(
            tab.key.as_str(),
            "project" | "console" | "output_log" | "ai_assistant"
        )));
        workbench.reset_dock_layout();
        assert!(!workbench.dock_layout.contains_tab_key("project"));
        assert!(workbench.dock_layout.split_ratio("center").is_none());
        let open_profile = EditorWorkbenchProfile {
            layout: EditorWorkbenchLayoutProfile {
                start_bottom_panel_open: true,
                ..profile.layout
            },
            ..profile
        };
        let open = EditorWorkbench::new_with_profile(width, 900.0, open_profile);
        assert_eq!(
            open.dock_layout.panel_tab_keys("console").unwrap(),
            ["console", "output_log"]
        );
        assert_eq!(
            open.dock_layout.split_ratio("center"),
            Some(if width < 760.0 { 0.72 } else { 0.94 })
        );
    }
}

#[test]
fn reset_keeps_the_active_file_original_tab_and_input_without_game_tab() {
    let mut workbench = EditorWorkbench::new(1440., 900.);
    workbench.open_text_document("Docs/保留.md", "原草稿".into());
    workbench.layout();
    let tab = workbench
        .all_panels()
        .into_iter()
        .find(|tab| tab.key == "text:Docs/保留.md")
        .unwrap();
    let author = workbench.read_state(|state| {
        let document = &state.text_documents["Docs/保留.md"];
        (
            document.input.id(),
            document.input.value().to_owned(),
            document.revision,
        )
    });
    workbench.reset_dock_layout();
    assert!(workbench.visible_tab_keys().contains(&tab.key));
    assert_eq!(
        workbench
            .all_panels()
            .into_iter()
            .find(|item| item.key == tab.key)
            .unwrap()
            .instance_id(),
        tab.instance_id()
    );
    assert_eq!(
        workbench.read_state(|state| {
            let document = &state.text_documents["Docs/保留.md"];
            (
                document.input.id(),
                document.input.value().to_owned(),
                document.revision,
            )
        }),
        author,
        "重置不能通过重造Input或写回相同文本恢复文件"
    );
    assert!(!workbench.dock_layout.contains_tab_key("game"));
    assert!(!workbench.visible_tab_keys().contains(&"game".into()));
}
