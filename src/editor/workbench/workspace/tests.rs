//! 工作区是真实 Dock 重排；面板/文档/会话及被浮出的标签保持各自身份。
use super::*;
use crate::{Theme, UiRuntime};

#[test]
fn presets_preserve_tabs_draft_and_detached_panel_identity() {
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    workbench.with_state(|state| state.ai_input.set_value("原草稿不能丢失"));
    let inspector = workbench.take_panel("inspector").unwrap();
    workbench.reattach_panel(DockPanelTab::new("plugin-tab", "自定义面板"));
    let mut before = workbench
        .all_panels()
        .iter()
        .map(|tab| tab.key.clone())
        .collect::<Vec<_>>();
    before.sort();
    for key in [AI, SCENE, AI, SCENE] {
        assert!(workbench.apply_ui_command(&EditorWorkbenchCommand::new(key)));
        let mut after = workbench
            .all_panels()
            .iter()
            .map(|tab| tab.key.clone())
            .collect::<Vec<_>>();
        after.sort();
        assert_eq!(after, before);
        assert!(!workbench.dock_layout.contains_tab_key(&inspector.key));
        assert_eq!(
            workbench.read_state(|state| state.ai_input.value().to_string()),
            "原草稿不能丢失"
        );
    }
}

#[test]
fn normal_workspace_keeps_scene_tall_and_ai_is_a_side_panel() {
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    workbench.reattach_panel(DockPanelTab::new("game", "游戏"));
    workbench.dock_layout.activate_tab_by_key("game");
    workbench.apply_ui_command(&EditorWorkbenchCommand::new(AI));
    let panels = workbench.dock_layout.get_active_panel_rects();
    let scene = panels.iter().find(|(id, _)| id == "scene").unwrap().1;
    let ai = panels
        .iter()
        .find(|(id, _)| id == "ai_assistant")
        .unwrap()
        .1;
    assert!(scene.height > 400.0);
    assert!(ai.x >= scene.right() && ai.height > scene.height);
    assert!(workbench.workspace_is_ai());
    workbench.apply_ui_command(&EditorWorkbenchCommand::new(SCENE));
    assert!(!workbench.workspace_is_ai());
    assert!(
        workbench
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(id, _)| id == "project")
    );
}

#[test]
fn toolbar_workspace_switch_is_consumed_without_backend_command_or_draft_loss() {
    let mut workbench = EditorWorkbench::new(1440.0, 900.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.with_state(|state| state.ai_input.set_value("保留"));
    let mut runtime = UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1440,
        900,
        Theme::light(),
    ));
    let root = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    let button = root.toolbar_item_rect(AI).expect("宽工作台显示工作区入口");
    let point = Point::new(
        button.x + button.width / 2.0,
        button.y + button.height / 2.0,
    );
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    let root = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert!(root.workspace_is_ai());
    assert!(root.take_host_commands().is_empty());
    assert_eq!(
        root.read_state(|state| state.ai_input.value().to_string()),
        "保留"
    );
}
