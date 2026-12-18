//! 实际两个Canvas组件和运行时焦点路由合同。
use super::*;
use xor_ui::core::{KeyCode, KeyboardEvent, KeyboardEventType, PointerButton, PointerPhase};
#[test]
fn scene_game_are_distinct_canvas_and_game_focus_bypasses_authoring_shortcuts() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    workbench
        .with_scene_canvas_mut(|canvas| canvas.config_mut().id = "xor-editor-scene".to_owned());
    workbench.with_game_canvas_mut(|canvas| canvas.config_mut().id = "xor-editor-game".to_owned());
    let tabs = workbench.visible_tab_keys();
    assert!(workbench.set_inline_play(true));
    assert!(!workbench.set_inline_play(true));
    assert_eq!(tabs, workbench.visible_tab_keys());
    assert!(!workbench.dock_layout.contains_tab_key("game"));
    let scene_id = workbench.with_scene_canvas_mut(|canvas| canvas.component_id());
    let game_id = workbench.with_game_canvas_mut(|canvas| canvas.component_id());
    assert_ne!(scene_id, game_id);
    assert_eq!(
        workbench.focused_canvas_id(Some(game_id)).as_deref(),
        Some("xor-editor-game")
    );
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let rect = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == "scene")
        .unwrap()
        .1;
    let content = EditorWorkbench::dock_content_rect(rect);
    let before = workbench.scene_tool();
    let mut runtime = xor_ui::UiRuntime::new(workbench);
    runtime.dispatch_event(&UiEvent::pointer(
        xor_ui::Point::new(content.x + 20.0, content.y + 20.0),
        PointerButton::Left,
        PointerPhase::Down,
    ));
    assert_eq!(runtime.focused(), Some(game_id));
    for key in [KeyCode::W, KeyCode::Delete] {
        let outcome = runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
            key,
            event_type: KeyboardEventType::Down,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            repeat: false,
        }));
        assert!(!outcome.consumed);
    }
    let workbench = runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap();
    assert_eq!(workbench.scene_tool(), before);
    assert!(workbench.take_host_commands().is_empty());
}
