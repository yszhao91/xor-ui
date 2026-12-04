//! 实际UiRuntime焦点/捕获路径：飞行不派发作者快捷键，文本和失焦仍沿原Owner。
use super::*;
use xor_ui::core::{PointerButton, PointerPhase, TextEvent, WindowEvent};

fn fixture() -> (xor_ui::UiRuntime, Point, ComponentId) {
    let mut workbench = EditorWorkbench::new(1200., 800.);
    workbench.with_scene_canvas_mut(|canvas| canvas.config_mut().id = "xor-editor-scene".into());
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let scene = workbench.with_scene_canvas_mut(|canvas| canvas.component_id());
    let rect = workbench
        .dock_layout
        .get_active_panel_rects()
        .into_iter()
        .find(|(id, _)| id == "scene")
        .unwrap()
        .1;
    let content = EditorWorkbench::dock_content_rect(rect);
    (
        xor_ui::UiRuntime::new(workbench),
        Point::new(
            content.x + content.width * 0.5,
            content.y + content.height * 0.5,
        ),
        scene,
    )
}

fn workbench(runtime: &mut xor_ui::UiRuntime) -> &mut EditorWorkbench {
    runtime
        .root_mut()
        .as_any_mut()
        .downcast_mut::<EditorWorkbench>()
        .unwrap()
}

#[test]
fn scene_navigation_real_runtime_fly_keys_do_not_change_tools_or_open_context_after_raw_motion() {
    let (mut runtime, point, scene) = fixture();
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        PointerButton::Right,
        PointerPhase::Down,
    ));
    assert_eq!(runtime.focused(), Some(scene));
    let before = workbench(&mut runtime).scene_tool();
    workbench(&mut runtime).set_scene_navigation_active(true);
    for text in ["w", "e", "q", "a"] {
        runtime.dispatch_event(&UiEvent::Text(TextEvent::new(text)));
    }
    assert_eq!(workbench(&mut runtime).scene_tool(), before);
    assert!(workbench(&mut runtime).take_host_commands().is_empty());
    // 原生raw运动没有CursorMoved；只标记实际使用，静止Up也不能误开右键菜单。
    workbench(&mut runtime).mark_scene_navigation_used();
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        PointerButton::Right,
        PointerPhase::Up,
    ));
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        PointerButton::Right,
        PointerPhase::Click,
    ));
    assert!(!workbench(&mut runtime).context_menu.is_open());
    assert!(
        workbench(&mut runtime)
            .state_snapshot()
            .context_menu_request
            .is_none()
    );
    runtime.dispatch_event(&UiEvent::Window(WindowEvent::Unfocused));
    assert!(!workbench(&mut runtime).scene_navigation_is_active());
}

#[test]
fn scene_navigation_real_runtime_console_text_keeps_input_priority() {
    let (mut runtime, _, _) = fixture();
    let root = workbench(&mut runtime);
    assert!(root.activate_panel_tab("console"));
    root.layout();
    let rect = EditorWorkbench::console_input_rect(root.console_content_rect().unwrap());
    root.set_scene_navigation_active(true);
    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        rect.x + 10.,
        rect.y + rect.height * 0.5,
    )));
    runtime.dispatch_event(&UiEvent::Text(TextEvent::new("wasdqe")));
    assert_eq!(
        workbench(&mut runtime)
            .state_snapshot()
            .console_input
            .value(),
        "wasdqe"
    );
    assert!(workbench(&mut runtime).take_host_commands().is_empty());
}
