//! 按职责搬迁的既有工作台合同。
use super::fixture::*;
use super::*;

#[test]
fn captured_prompt_click_commits_once_and_releases_input() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000., 700.));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::F2));
    let bounds = runtime.overlays().last().unwrap().bounds;
    let ok = crate::Point::new(bounds.right() - 58., bounds.bottom() - 29.);
    runtime.dispatch_event(&UiEvent::pointer_down(ok));
    runtime.dispatch_event(&UiEvent::pointer_up(ok));
    let result = runtime.dispatch_event(&UiEvent::pointer_click(ok));
    assert!(result.consumed);
    assert_eq!(result.pointer_capture, None);
    assert_eq!(result.ime_candidate_area, None);
    assert!(runtime.overlays().is_empty());
    assert_eq!(
        workbench(&mut runtime)
            .take_host_commands()
            .iter()
            .filter(|cmd| cmd.key == "edit/rename")
            .count(),
        1
    );
    runtime.synchronize();
    assert!(workbench(&mut runtime).take_host_commands().is_empty());
}

#[test]
fn rename_prompt_traps_tab_drags_and_excludes_hidden_fields() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000., 700.));
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::F2));
    let input = runtime.focused().expect("改名框");
    let initial = runtime.overlays().last().unwrap().bounds;
    let tab = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    assert_eq!(tab.focused, Some(input));
    assert!(tab.closed_overlays.is_empty());
    let start = crate::Point::new(initial.x + 30., initial.y + 14.);
    let end = crate::Point::new(start.x + 60., start.y + 42.);
    runtime.dispatch_event(&UiEvent::pointer_down(start));
    runtime.dispatch_event(&UiEvent::pointer_move(end));
    runtime.dispatch_event(&UiEvent::pointer_up(end));
    let moved = runtime.overlays().last().unwrap().bounds;
    assert_eq!((moved.x, moved.y), (initial.x + 60., initial.y + 42.));
    let cancel = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert_eq!(cancel.focused, None);
    assert_eq!(cancel.ime_candidate_area, None);
    assert_eq!(cancel.pointer_capture, None);
    assert!(workbench(&mut runtime).take_host_commands().is_empty());
    runtime.synchronize_native_focus(input, true);
    assert_ne!(runtime.focused(), Some(input));
}

#[test]
fn f2_rename_prompt_routes_typed_command_with_entity_identity() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000.0, 700.0));
    let selected_id = workbench(&mut runtime).selected_entity_id();
    let selected_label = workbench(&mut runtime)
        .state_snapshot()
        .entities
        .iter()
        .find(|entity| entity.id == selected_id)
        .map(|entity| entity.label.clone())
        .expect("默认工作台必须有可重命名的主选项");
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::F2));
    assert!(workbench(&mut runtime).prompt_dialog.is_open());
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Enter));

    let commands = workbench(&mut runtime).take_host_commands();
    let rename = commands
        .iter()
        .find(|command| command.key == "edit/rename")
        .expect("rename command");
    let payload = rename.payload.as_deref().expect("rename payload");
    assert!(payload.contains(&format!("\"entity_id\":\"{selected_id}\"")));
    assert!(payload.contains(&format!("\"name\":\"{selected_label}\"")));
}

#[test]
fn control_o_queues_open_project_for_the_host_dialog() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000.0, 700.0));
    let outcome = runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
        key: KeyCode::O,
        event_type: KeyboardEventType::Down,
        ctrl: true,
        shift: false,
        alt: false,
        meta: false,
        repeat: false,
    }));
    let commands = workbench(&mut runtime).take_host_commands();
    let open = commands
        .iter()
        .find(|command| command.key == "file/open_project")
        .expect("打开项目命令");
    assert!(open.payload.is_none());
    assert!(!workbench(&mut runtime).prompt_dialog.is_open());
    let action = outcome
        .application_actions
        .iter()
        .find(|action| action.name == EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION)
        .expect("项目文件选择器请求");
    let request: EditorProjectFileDialogRequest =
        serde_json::from_str(action.payload.as_deref().expect("请求参数")).expect("有效请求");
    assert_eq!(
        request.operation,
        EditorProjectFileDialogOperation::OpenProject
    );
    assert_eq!(request.command_key, "file/open_project");
}

#[test]
fn global_history_shortcuts_reach_workbench_without_inspector_focus() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000.0, 700.0));
    for (key, expected) in [(KeyCode::Z, "edit/undo"), (KeyCode::Y, "edit/redo")] {
        runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
            key,
            event_type: KeyboardEventType::Down,
            ctrl: true,
            shift: false,
            alt: false,
            meta: false,
            repeat: false,
        }));
        assert_eq!(
            workbench(&mut runtime).take_host_commands()[0].key,
            expected
        );
    }
}

#[test]
fn project_and_level_shortcuts_route_to_owned_lifecycle_commands() {
    let mut runtime = UiRuntime::new(EditorWorkbench::new(1000.0, 700.0));
    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
        key: KeyCode::S,
        event_type: KeyboardEventType::Down,
        ctrl: true,
        shift: false,
        alt: false,
        meta: false,
        repeat: false,
    }));
    assert_eq!(
        workbench(&mut runtime).take_host_commands()[0].key,
        "file/save_project"
    );

    runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent {
        key: KeyCode::N,
        event_type: KeyboardEventType::Down,
        ctrl: true,
        shift: true,
        alt: false,
        meta: false,
        repeat: false,
    }));
    let create = workbench(&mut runtime)
        .take_host_commands()
        .into_iter()
        .find(|command| command.key == "file/new_project_3d")
        .expect("new project command");
    assert!(create.payload.is_none());
    assert!(!workbench(&mut runtime).prompt_dialog.is_open());
}
