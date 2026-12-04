//! 工作台按职责拆分的既有行为合同。

use super::{fixture::*, *};
use xor_ui::ImeEvent;
use xor_ui::core::UiRuntime;

#[test]
fn editor_workbench_console_history_button_submits_console_history_command() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    assert!(workbench.activate_panel_tab("console"));
    let content = workbench
        .console_content_rect()
        .expect("active console content");
    let history_button = panels::console_history_rect(content);

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            history_button.x + 4.0,
            history_button.y + 2.0
        ))),
        EventPropagation::Stop
    );

    let mut commands = workbench.take_host_commands();
    assert_eq!(commands.len(), 1);
    let command = commands.remove(0);
    assert_eq!(command.key, "console/execute");
    assert_eq!(command.payload.as_deref(), Some("history"));
    assert_eq!(
        workbench.state_snapshot().console.last_command(),
        Some("history")
    );
}

#[test]
fn editor_console_input_uses_input_component_state() {
    let content = Rect::new(48.0, 96.0, 360.0, 220.0);
    let expected = panels::console_input_rect(content);
    let mut state = EditorWorkbenchState::default();
    state.focus_console();
    state.console_input.set_value("spawn");
    state.console_input.ime_state.preedit = Some("_player".to_string());
    state.console_input.ime_state.cursor = Some(7);

    let input = panels::console_input_for_state(content, &state);

    assert_eq!(input.config.prefix.as_deref(), Some("xor>"));
    assert_eq!(input.config.placeholder, t("editor.type_command"));
    assert_eq!(input.config.value, "spawn");
    assert!(input.focused);
    assert_eq!(input.cursor_position, "spawn".chars().count());
    assert_eq!(input.ime_state.preedit.as_deref(), Some("_player"));
    assert_close(
        "console input x",
        input.transform.local_transform.m13,
        expected.x,
    );
    assert_close(
        "console input y",
        input.transform.local_transform.m23,
        expected.y,
    );
    assert_close(
        "console input width",
        input.local_bounds().width,
        expected.width,
    );
    assert_close(
        "console input height",
        input.local_bounds().height,
        expected.height,
    );
}

#[test]
fn editor_workbench_console_accepts_text_and_enter_commit() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    assert!(workbench.activate_panel_tab("console"));
    let content = workbench
        .console_content_rect()
        .expect("active console content");
    let input = EditorWorkbench::console_input_rect(content);

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            input.x + 10.0,
            input.y + input.height / 2.0
        ))),
        EventPropagation::Stop
    );
    assert!(workbench.state_snapshot().console_input.focused);

    assert_eq!(
        workbench.handle_event(&UiEvent::Ime(ImeEvent::Commit("spawn_player".to_string()))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.state_snapshot().console_input.value(),
        "spawn_player"
    );

    assert_eq!(
        workbench.handle_event(&UiEvent::Keyboard(KeyboardEvent {
            key: KeyCode::Enter,
            event_type: KeyboardEventType::Down,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            repeat: false,
        })),
        EventPropagation::Stop
    );
    let state = workbench.state_snapshot();
    assert_eq!(state.console_input.value(), "");
    assert_eq!(state.console.last_command(), Some("spawn_player"));
}

#[test]
fn editor_workbench_console_focus_is_owned_by_runtime() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();

    assert!(workbench.activate_panel_tab("console"));
    let content = workbench
        .console_content_rect()
        .expect("active console content");
    let input = EditorWorkbench::console_input_rect(content);
    let scene = workbench
        .dock_layout
        .panel_rect("scene")
        .expect("scene panel rect");
    let mut runtime = UiRuntime::new(workbench);

    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        input.x + 10.0,
        input.y + input.height / 2.0,
    )));
    assert!(runtime.focused().is_some());
    assert!(
        runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .expect("editor root")
            .state_snapshot()
            .console_input
            .focused
    );

    runtime.dispatch_event(&UiEvent::pointer_click(Point::new(
        scene.x + scene.width / 2.0,
        scene.y + scene.height / 2.0,
    )));
    assert_eq!(runtime.focused(), None);
    assert!(
        !runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<EditorWorkbench>()
            .expect("editor root")
            .state_snapshot()
            .console_input
            .focused
    );
}

#[test]
fn editor_workbench_console_ime_preedit_suppresses_enter_submit() {
    let mut workbench = reference_workbench(980.0, 640.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    workbench.with_state(|state| state.set_scene_tool(SceneToolMode::Rect));

    assert!(workbench.activate_panel_tab("console"));
    let content = workbench
        .console_content_rect()
        .expect("active console content");
    let input = EditorWorkbench::console_input_rect(content);

    assert_eq!(
        workbench.handle_event(&UiEvent::pointer_click(Point::new(
            input.x + 10.0,
            input.y + input.height / 2.0
        ))),
        EventPropagation::Stop
    );
    assert_eq!(
        workbench.handle_event(&UiEvent::Ime(ImeEvent::Preedit("ni".to_string(), Some(2)))),
        EventPropagation::Stop
    );
    assert!(
        workbench
            .state_snapshot()
            .console_input
            .ime_state
            .preedit
            .is_some()
    );

    assert_eq!(
        workbench.handle_event(&UiEvent::key_down(KeyCode::W)),
        EventPropagation::Stop
    );
    assert_eq!(workbench.state_snapshot().scene_tool, SceneToolMode::Rect);

    assert_eq!(
        workbench.handle_event(&UiEvent::Keyboard(KeyboardEvent {
            key: KeyCode::Enter,
            event_type: KeyboardEventType::Down,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            repeat: false,
        })),
        EventPropagation::Stop
    );
    let state = workbench.state_snapshot();
    assert_eq!(state.console_input.value(), "");
    assert_eq!(state.console.last_command(), None);
    assert!(state.console_input.ime_state.preedit.is_some());

    assert_eq!(
        workbench.handle_event(&UiEvent::Ime(ImeEvent::Commit("你".to_string()))),
        EventPropagation::Stop
    );
    let state = workbench.state_snapshot();
    assert_eq!(state.console_input.value(), "你");
    assert!(state.console_input.ime_state.preedit.is_none());

    assert_eq!(
        workbench.handle_event(&UiEvent::Keyboard(KeyboardEvent {
            key: KeyCode::Enter,
            event_type: KeyboardEventType::Down,
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
            repeat: false,
        })),
        EventPropagation::Stop
    );
    let state = workbench.state_snapshot();
    assert_eq!(state.console_input.value(), "");
    assert_eq!(state.console.last_command(), Some("你"));
}
