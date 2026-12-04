//! 按职责搬迁的既有工作台合同。
use super::fixture::*;
use super::*;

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
