//! 原Explorer/资源页真实焦点；不在首次与repeat之间消费原Host队列。
use super::*;

fn delete(runtime: &mut UiRuntime, repeat: bool) {
    let mut event = KeyboardEvent::new(KeyCode::Delete, KeyboardEventType::Down);
    event.repeat = repeat;
    let outcome = runtime.dispatch_event(&UiEvent::Keyboard(event));
    assert!(outcome.application_actions.is_empty());
    assert!(outcome.clipboard_commands.is_empty());
}

#[test]
fn explorer_delete_typematic_does_not_queue_a_second_file_intent() {
    for resources in [false, true] {
        // 原fixture先实际绘制、点击条目并确认Runtime焦点与选择；不是直接伪造focus。
        let (mut runtime, _) = fixture(resources);
        let before = wb(&mut runtime).read_state(|s| {
            (
                s.project_browser.selected.clone(),
                s.ai_input.id(),
                s.ai_input.value().to_owned(),
                s.ai_input.content_generation(),
            )
        });
        delete(&mut runtime, false);
        let first = wb(&mut runtime).read_state(|s| {
            assert_eq!(
                s.host_commands.len(),
                1,
                "首次真实Delete必须形成一份原Host意图"
            );
            let command = &s.host_commands[0];
            assert_eq!(command.key, "project/files");
            let payload: serde_json::Value =
                serde_json::from_str(command.payload.as_deref().unwrap()).unwrap();
            assert_eq!(
                payload,
                serde_json::json!({"action":"delete","path":"a.md"})
            );
            (command.payload.clone(), command.workspace_scope.clone())
        });
        for _ in 0..4 {
            delete(&mut runtime, true);
        }
        // 这里才第一次消费Host批次，不能用预清空队列掩盖同键重复。
        let commands = wb(&mut runtime).take_host_commands();
        eprintln!(
            "EXPLORER_DELETE_REPEAT resources={resources} original_host_intents={}",
            commands.len()
        );
        assert_eq!(commands.len(), 1, "一次按住Delete不能排多份破坏性文件意图");
        assert_eq!(
            (
                commands[0].payload.clone(),
                commands[0].workspace_scope.clone()
            ),
            first
        );
        assert_eq!(
            wb(&mut runtime).read_state(|s| (
                s.project_browser.selected.clone(),
                s.ai_input.id(),
                s.ai_input.value().to_owned(),
                s.ai_input.content_generation(),
            )),
            before
        );
        let owner = wb(&mut runtime).component_id;
        assert_eq!(runtime.focused(), Some(owner));
        runtime.dispatch_event(&UiEvent::Keyboard(KeyboardEvent::new(
            KeyCode::Delete,
            KeyboardEventType::Up,
        )));
        delete(&mut runtime, false);
        let fresh = wb(&mut runtime).take_host_commands();
        assert_eq!(
            fresh.len(),
            1,
            "下一次明确按下仍须可执行，不可永久禁用Delete"
        );
        assert_eq!(
            (fresh[0].payload.clone(), fresh[0].workspace_scope.clone()),
            first
        );
    }
}
