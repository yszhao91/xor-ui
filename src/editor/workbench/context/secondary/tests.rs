//! 原UiRuntime的右键工具/菜单互斥与真实选区保持；不冒称领域/GPU验收。
use super::*;
use crate::{
    EditorCommandShortcut, EditorWorkbenchProfile, SceneEditModeDescriptor, SceneEditModeId, Theme,
    UIRenderContext, UiRuntime,
};
const SHORTCUTS: [EditorCommandShortcut; 1] = [EditorCommandShortcut::new(
    KeyCode::Escape,
    "edit/cancel_context",
)];
fn root(runtime: &mut UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}
fn setup(tool: SceneToolMode) -> (UiRuntime, Point) {
    setup_profile(tool, &SHORTCUTS)
}
fn setup_profile(
    tool: SceneToolMode,
    shortcuts: &'static [EditorCommandShortcut],
) -> (UiRuntime, Point) {
    let mut profile = EditorWorkbenchProfile::default();
    profile.interaction.shortcuts = shortcuts;
    let workbench = EditorWorkbench::new_with_profile(1200., 800., profile);
    workbench.register_scene_edit_mode(
        SceneEditModeDescriptor::new(
            SceneEditModeId::new("test_direct"),
            "直接工具",
            SemanticIcon::DirectModel,
        )
        .default_tool(SceneToolMode::Select)
        .capabilities([SceneEditCapability::PRESERVE_TOOL_CONTEXT]),
    );
    assert!(workbench.enter_scene_edit_mode(SceneEditModeId::new("test_direct")));
    workbench.with_state(|s| s.set_scene_tool(tool));
    let mut runtime = UiRuntime::new(workbench);
    root(&mut runtime).layout();
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        800,
        Theme::light(),
    ));
    let rect = root(&mut runtime).scene_canvas_world_rect().unwrap();
    let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    (runtime, point)
}
fn right(runtime: &mut UiRuntime, p: Point) {
    for phase in [PointerPhase::Down, PointerPhase::Up, PointerPhase::Click] {
        runtime.dispatch_event(&UiEvent::pointer(p, PointerButton::Right, phase));
    }
}
#[test]
fn secondary_runtime_line_owns_release_tail_and_preserves_actual_selection() {
    let (mut runtime, point) = setup(SceneToolMode::Line);
    let selected = root(&mut runtime).selected_entity_ids();
    right(&mut runtime, point);
    let commands = root(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "edit/cancel_context");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(commands[0].payload.as_deref().unwrap()).unwrap()
            ["interaction_scope"],
        "secondary"
    );
    assert_eq!(root(&mut runtime).scene_tool(), SceneToolMode::Line);
    assert_eq!(root(&mut runtime).selected_entity_ids(), selected);
    assert!(!root(&mut runtime).context_menu.is_open());
    assert!(root(&mut runtime).take_context_menu_request().is_none());
}
#[test]
fn secondary_runtime_eraser_resets_tool_but_next_idle_right_keeps_original_menu() {
    let (mut runtime, point) = setup(SceneToolMode::Eraser);
    right(&mut runtime, point);
    assert_eq!(root(&mut runtime).scene_tool(), SceneToolMode::Select);
    assert_eq!(root(&mut runtime).take_host_commands().len(), 1);
    assert!(!root(&mut runtime).context_menu.is_open());
    right(&mut runtime, point);
    assert!(root(&mut runtime).context_menu.is_open());
    assert!(root(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn secondary_runtime_never_reuses_an_unrelated_escape_action() {
    const OTHER: [EditorCommandShortcut; 1] = [EditorCommandShortcut::new(
        KeyCode::Escape,
        "selection/clear",
    )];
    let (mut runtime, point) = setup_profile(SceneToolMode::Line, &OTHER);
    let selected = root(&mut runtime).selected_entity_ids();
    right(&mut runtime, point);
    assert!(root(&mut runtime).take_host_commands().is_empty());
    assert_eq!(root(&mut runtime).scene_tool(), SceneToolMode::Line);
    assert_eq!(root(&mut runtime).selected_entity_ids(), selected);
    assert!(root(&mut runtime).context_menu.is_open());
}

#[test]
fn secondary_runtime_captured_eraser_claims_once_without_replaying_canvas_pointer_events() {
    use std::sync::{Arc, Mutex};
    let (mut runtime, point) = setup(SceneToolMode::Eraser);
    let selected = root(&mut runtime).selected_entity_ids();
    let events = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&events);
    root(&mut runtime).with_scene_canvas_mut(|canvas| {
        canvas.set_interaction_fn(Box::new(move |event| captured.lock().unwrap().push(event)));
    });
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        PointerButton::Left,
        PointerPhase::Down,
    ));
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    right(&mut runtime, point);
    let commands = root(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1, "捕获与普通路由共用原单次命令");
    assert_eq!(commands[0].key, "edit/cancel_context");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(commands[0].payload.as_deref().unwrap()).unwrap()
            ["interaction_scope"],
        "secondary"
    );
    assert_eq!(root(&mut runtime).scene_tool(), SceneToolMode::Select);
    assert_eq!(root(&mut runtime).selected_entity_ids(), selected);
    assert!(!root(&mut runtime).context_menu.is_open());
    assert!(root(&mut runtime).take_context_menu_request().is_none());
    let events = events.lock().unwrap();
    for phase in [
        crate::CanvasPointerPhase::Down,
        crate::CanvasPointerPhase::Up,
        crate::CanvasPointerPhase::Click,
    ] {
        assert_eq!(events.iter().filter(|event| matches!(event,
            crate::CanvasInteractionEvent::Pointer { pointer, button: Some(PointerButton::Right), .. }
            if pointer.phase == phase)).count(), 1, "每个真实阶段只派发一次: {phase:?}");
    }
    drop(events);
    runtime.dispatch_event(&UiEvent::pointer(
        point,
        PointerButton::Left,
        PointerPhase::Up,
    ));
    assert!(root(&mut runtime).take_host_commands().is_empty());
    assert_eq!(root(&mut runtime).scene_tool(), SceneToolMode::Select);
    assert_eq!(root(&mut runtime).selected_entity_ids(), selected);
}
