//! 用实际工具模型检查编辑、运行和文本上下文，在小窗仍能返回命令面板。
use super::*;
use crate::{CommandPaletteItem, EditorWorkbenchInteractionProfile, SemanticIcon};

fn control(key: &'static str, icon: SemanticIcon) -> ToolbarButtonSpec {
    ToolbarButtonSpec {
        key,
        icon,
        label: "",
        tooltip_key: "editor.tooltip_play_f5",
        command_key: None,
        tool: None,
        width: 32.,
    }
}

#[test]
fn contextual_toolbar_keeps_runtime_and_document_actions_separate() {
    static BUTTONS: std::sync::LazyLock<Vec<ToolbarButtonSpec>> = std::sync::LazyLock::new(|| {
        vec![
            control("play", SemanticIcon::Play),
            control("pause", SemanticIcon::Pause),
            control("step", SemanticIcon::Step),
            ToolbarButtonSpec {
                command_key: Some("runtime/fullscreen"),
                ..control("fullscreen", SemanticIcon::Fullscreen)
            },
        ]
    });
    let profile = EditorWorkbenchProfile {
        compact_shell: true,
        layout: EditorWorkbenchLayoutProfile {
            sidebar_function_tabs: true,
            ..Default::default()
        },
        toolbar_compact: &BUTTONS,
        toolbar_wide: &BUTTONS,
        interaction: EditorWorkbenchInteractionProfile {
            runtime_controls: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut w = EditorWorkbench::new_with_profile(1440., 840., profile);
    w.enable_project_browser("Mixed");
    let initial = w.dock_layout_snapshot().unwrap();
    EditorWorkbench::validate_dock_layouts([&initial]).unwrap();
    w.enable_project_browser("Adopted");
    let adopted = w.dock_layout_snapshot().unwrap();
    assert_eq!(
        serde_json::to_value(&initial).unwrap(),
        serde_json::to_value(&adopted).unwrap()
    );
    w.restore_dock_layout(adopted).unwrap();
    w.synchronize_project_document_shell(true);
    assert!(w.dock_layout.is_panel_visible("project-object-tree"));
    w.activate_panel_tab("scene");
    w.set_inline_play(true);
    w.synchronize_toolbar_model();
    assert_eq!(w.toolbar_surface(), Surface::Game);
    w.dispatch_action(EditorAction::TogglePlayMode);
    assert_eq!(w.take_host_commands()[0].key, "runtime/toggle_play");
    assert!(!w.read_state(|s| s.play_mode));
    use crate::EditorRuntimeState as R;
    for (status, expected) in [
        (R::Editing, &["play", "window_play", "fullscreen"][..]),
        (R::Initializing, &["play"][..]),
        (R::Playing, &["play", "pause", "fullscreen"][..]),
        (R::Paused, &["play", "pause", "step", "fullscreen"][..]),
    ] {
        w.set_runtime_state(status);
        w.synchronize_toolbar_model();
        for key in ["play", "window_play", "pause", "step", "fullscreen"] {
            let item = w.toolbar.items.iter().find(|v| v.key == key);
            assert_eq!(item.is_some(), expected.contains(&key), "{status:?} {key}");
            if let Some(entry) = item {
                assert!(!entry.disabled, "{status:?} {key}");
            }
        }
        assert_eq!(
            w.toolbar
                .items
                .iter()
                .any(|i| i.icon == Some(SemanticIcon::Stop)),
            matches!(status, R::Playing | R::Paused)
        );
    }
    w.set_runtime_state(R::Editing);
    w.set_inline_play(false);
    w.set_document_tool_contribution(Some((
        "Markdown".into(),
        vec![CommandPaletteItem::new("text/preview", "预览").icon(SemanticIcon::Visible)],
    )));
    w.synchronize_toolbar_model();
    assert_eq!(w.toolbar_surface(), Surface::Document);
    assert!(!w.dock_layout.is_panel_visible("project-object-tree"));
    assert!(
        !w.hidden_dock_panels()
            .iter()
            .any(|id| id == "project-object-tree")
    );
    assert!(
        w.toolbar
            .items
            .iter()
            .any(|v| v.key == "ribbon/command/text/preview")
    );
    assert!(!w.toolbar.items.iter().any(|v| v.key == "play"));
    w.set_document_tool_contribution(None);
    w.activate_panel_tab("scene");
    w.synchronize_toolbar_model();
    assert_eq!(w.toolbar_surface(), Surface::Scene);
    assert!(w.dock_layout.is_panel_visible("project-object-tree"));
    assert!(
        !w.toolbar
            .items
            .iter()
            .any(|v| v.key.contains("text/preview"))
    );
    let layout = w.visible_tab_keys();
    assert!(w.set_game_exclusive(true));
    assert!(w.scene_canvas_world_rect().is_none());
    assert!(w.set_game_exclusive(false));
    assert_eq!(w.visible_tab_keys(), layout);
}
