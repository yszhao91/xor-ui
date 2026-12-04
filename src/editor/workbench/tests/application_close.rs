//! 应用退出只复用原Modal/close_resolve，一次按钮决定只发一次原宿主命令。
use super::*;

#[test]
fn application_confirmation_three_choices_route_original_close_resolve_once() {
    for resolution in ["save", "discard", "cancel"] {
        let mut workbench = EditorWorkbench::new(1200.0, 800.0);
        let selected = workbench.selected_entity_ids();
        workbench.open_application_close_confirmation("same-original-close".into());
        assert!(workbench.is_close_confirmation_open());
        workbench.resolve_document_close(resolution);
        assert!(!workbench.is_close_confirmation_open());
        let commands = workbench.take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, "workspace/close_resolve");
        let payload: serde_json::Value =
            serde_json::from_str(commands[0].payload.as_ref().unwrap()).unwrap();
        assert_eq!(
            payload,
            serde_json::json!({"application_close_token":"same-original-close", "resolution":resolution})
        );
        assert_eq!(workbench.selected_entity_ids(), selected);
        workbench.resolve_document_close(resolution);
        assert!(workbench.take_host_commands().is_empty());
    }
}

#[test]
fn application_confirmation_does_not_become_document_or_workspace_close() {
    let mut workbench = EditorWorkbench::new(1200.0, 800.0);
    workbench.open_application_close_confirmation("application".into());
    workbench.resolve_document_close("discard");
    let commands = workbench.take_host_commands();
    let payload: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_ref().unwrap()).unwrap();
    assert!(payload.get("session_id").is_none());
    assert!(payload.get("document_id").is_none());
    assert!(workbench.pending_document_close_id.is_none());
    assert!(workbench.pending_workspace_close_id.is_none());
}

fn runtime_workbench(runtime: &mut crate::UiRuntime) -> &mut EditorWorkbench {
    runtime.root_mut().as_any_mut().downcast_mut().unwrap()
}

fn captured_confirmation(button: usize) -> (crate::UiRuntime, Point, Vec<String>) {
    let mut workbench = super::fixture::reference_workbench(1200.0, 800.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let selected = workbench.selected_entity_ids();
    workbench.open_application_close_confirmation("captured-close".into());
    let mut runtime = crate::UiRuntime::new(workbench);
    runtime.render(&mut UIRenderContext::new_headless(
        1200,
        800,
        crate::Theme::light(),
    ));
    let rect = runtime_workbench(&mut runtime)
        .document_close_dialog
        .custom_button_rect_for_test(button)
        .expect("原Footer已绘制真实按钮");
    let point = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    runtime.dispatch_event(&UiEvent::pointer_move(point));
    let capture = runtime_workbench(&mut runtime)
        .document_close_dialog
        .pointer_capture_registration()
        .expect("可拖动Modal真实拥有捕获");
    assert_eq!(runtime.pointer_capture(), Some(capture));
    assert_eq!(runtime.overlays().len(), 1);
    assert!(
        runtime_workbench(&mut runtime)
            .take_host_commands()
            .is_empty()
    );
    (runtime, point, selected)
}

#[test]
fn captured_footer_short_click_resolves_each_choice_once_and_returns_its_capabilities() {
    for (button, resolution) in [(0, "save"), (1, "discard"), (2, "cancel")] {
        let (mut runtime, point, selected) = captured_confirmation(button);
        runtime.dispatch_event(&UiEvent::pointer_down(point));
        assert!(
            runtime_workbench(&mut runtime)
                .take_host_commands()
                .is_empty()
        );
        // 原生短Release只生成Click，不依赖额外Up才能关闭。
        let clicked = runtime.dispatch_event(&UiEvent::pointer_click(point));
        assert!(clicked.consumed);
        assert_eq!(clicked.pointer_capture, None);
        assert_eq!(runtime.pointer_capture(), None);
        assert!(runtime.overlays().is_empty());
        let workbench = runtime_workbench(&mut runtime);
        assert!(!workbench.is_close_confirmation_open());
        assert_eq!(workbench.selected_entity_ids(), selected);
        let commands = workbench.take_host_commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].key, "workspace/close_resolve");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(commands[0].payload.as_ref().unwrap())
                .unwrap(),
            serde_json::json!({"application_close_token":"captured-close","resolution":resolution})
        );
        assert!(!workbench.consume_document_close_action(&mut crate::EventCtx::default()));
        runtime.synchronize();
        assert!(runtime.overlays().is_empty());
        assert_eq!(runtime.pointer_capture(), None);
        assert!(
            runtime_workbench(&mut runtime)
                .take_host_commands()
                .is_empty()
        );
    }
}

#[test]
fn captured_cancel_returns_keyboard_and_real_canvas_pointer_routing() {
    let (mut runtime, point, selected) = captured_confirmation(2);
    runtime.dispatch_event(&UiEvent::pointer_down(point));
    runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(
        runtime_workbench(&mut runtime).take_host_commands().len(),
        1
    );
    assert_eq!(
        runtime_workbench(&mut runtime).selected_entity_ids(),
        selected
    );
    // 不做额外refocus：Cancel后的原Ctrl+Z必须已能送至宿主命令。
    let mut undo = crate::KeyboardEvent::new(KeyCode::Z, crate::KeyboardEventType::Down);
    undo.ctrl = true;
    assert!(runtime.dispatch_event(&UiEvent::Keyboard(undo)).consumed);
    let commands = runtime_workbench(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "edit/undo");

    let workbench = runtime_workbench(&mut runtime);
    let content = EditorWorkbench::dock_content_rect(
        workbench
            .dock_layout
            .panel_rect("scene")
            .expect("原Scene可见"),
    );
    let scene = workbench.read_state(|state| EditorWorkbench::scene_viewport_rect(content, state));
    let canvas_id = workbench.with_scene_canvas_mut(|canvas| canvas.component_id());
    let point = Point::new(scene.x + scene.width * 0.5, scene.y + scene.height * 0.5);
    let down = runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(down.consumed);
    assert_eq!(runtime.focused(), Some(canvas_id));
    assert_eq!(runtime.pointer_capture(), Some(canvas_id));
    let clicked = runtime.dispatch_event(&UiEvent::pointer_click(point));
    assert_eq!(clicked.pointer_capture, None);
    assert!(runtime.overlays().is_empty());
    assert!(!runtime_workbench(&mut runtime).is_close_confirmation_open());
    assert!(
        runtime_workbench(&mut runtime)
            .take_host_commands()
            .is_empty()
    );
}

#[test]
fn application_close_escape_resolves_cancel_once_during_original_reconciliation() {
    let (mut runtime, _, selected) = captured_confirmation(2);
    let escaped = runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    assert!(escaped.consumed);
    assert_eq!(escaped.pointer_capture, None);
    assert!(runtime.overlays().is_empty());
    let workbench = runtime_workbench(&mut runtime);
    assert!(!workbench.is_close_confirmation_open());
    assert!(workbench.pending_document_close_id.is_none());
    assert!(workbench.pending_workspace_close_id.is_none());
    assert_eq!(workbench.selected_entity_ids(), selected);
    let commands = workbench.take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "workspace/close_resolve");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(commands[0].payload.as_ref().unwrap()).unwrap(),
        serde_json::json!({"application_close_token":"captured-close","resolution":"cancel"})
    );
    for _ in 0..3 {
        runtime.synchronize();
        assert_eq!(runtime.pointer_capture(), None);
        assert!(runtime.overlays().is_empty());
        assert!(
            runtime_workbench(&mut runtime)
                .take_host_commands()
                .is_empty()
        );
    }
}

#[test]
fn application_close_reconciliation_does_not_consume_other_prompt_actions() {
    let mut workbench = super::fixture::reference_workbench(1200.0, 800.0);
    workbench.update_transform(&Transform2D::identity());
    workbench.layout();
    let selected = workbench.selected_entity_id();
    let label = workbench.read_state(|state| {
        state
            .entities
            .iter()
            .find(|entity| entity.id == selected)
            .unwrap()
            .label
            .clone()
    });
    let mut runtime = crate::UiRuntime::new(workbench);
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::F2))
            .consumed
    );
    assert!(runtime_workbench(&mut runtime).prompt_dialog.is_open());
    assert!(!runtime_workbench(&mut runtime).is_close_confirmation_open());
    runtime.synchronize();
    assert!(
        runtime_workbench(&mut runtime)
            .take_host_commands()
            .is_empty()
    );
    assert!(
        runtime
            .dispatch_event(&UiEvent::key_down(KeyCode::Enter))
            .consumed
    );
    assert!(!runtime_workbench(&mut runtime).prompt_dialog.is_open());
    let commands = runtime_workbench(&mut runtime).take_host_commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "edit/rename");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(commands[0].payload.as_ref().unwrap()).unwrap(),
        serde_json::json!({"entity_id":selected,"name":label})
    );
    runtime.synchronize();
    assert!(
        runtime_workbench(&mut runtime)
            .take_host_commands()
            .is_empty()
    );
}
