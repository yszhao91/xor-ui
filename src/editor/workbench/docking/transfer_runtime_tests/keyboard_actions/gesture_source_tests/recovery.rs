//! 取消尾后下一真实手势仍能执行当前语义；命令只观察原宿主包装。
use super::*;

pub(super) fn fresh_pointer(
    runtime: &mut UiRuntime,
    submit: bool,
    key: &str,
) -> Vec<EditorWorkbenchCommand> {
    let (point, id) = action_point(runtime, submit, key);
    let down = runtime.dispatch_event(&UiEvent::pointer_down(point));
    assert!(down.application_actions.is_empty());
    assert!(wb(runtime).take_host_commands().is_empty());
    assert_eq!(runtime.focused(), Some(id));
    let commands = release_original_tail(runtime, point);
    assert_eq!(commands.len(), 1, "freshDown的Up/Click只允许一个原命令");
    commands
}
pub(super) fn inner(commands: &[EditorWorkbenchCommand], expected: &str) -> serde_json::Value {
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].key, "ai/editor_command");
    let value: serde_json::Value =
        serde_json::from_str(commands[0].payload.as_deref().unwrap()).unwrap();
    assert_eq!(value["view_id"], KEY);
    assert_eq!(value["key"], expected);
    value["payload"]
        .as_str()
        .map_or(serde_json::Value::Null, |payload| {
            serde_json::from_str(payload).unwrap()
        })
}

#[test]
fn ai_gesture_source_fresh_send_after_conversation_cancel_uses_current_draft_once() {
    let mut runtime = ready(false);
    let others = other_authors(&mut runtime);
    let old_input = snapshot(&mut runtime, KEY).input;
    let point = begin_real_press(&mut runtime, true, "send");
    let mut replacement = model("new-conversation-after-cancel");
    replacement.draft = "当前会话新草稿🧩".into();
    let expected = replacement.draft.clone();
    wb(&mut runtime).set_chat_editor_model(KEY, replacement);
    runtime.synchronize();
    render(&mut runtime);
    assert!(release_original_tail(&mut runtime, point).is_empty());
    assert_eq!(snapshot(&mut runtime, KEY).draft, expected);
    let commands = fresh_pointer(&mut runtime, true, "send");
    assert_eq!(inner(&commands, "ai/submit")["prompt"], expected);
    assert!(snapshot(&mut runtime, KEY).draft.is_empty());
    assert_eq!(snapshot(&mut runtime, KEY).input, old_input);
    assert_eq!(other_authors(&mut runtime), others);
}

#[test]
fn ai_gesture_source_fresh_new_and_retry_keep_fixed_commands_and_original_tooltips() {
    for retry in [false, true] {
        let mut runtime = ready(false);
        let original = snapshot(&mut runtime, KEY);
        let others = other_authors(&mut runtime);
        if retry {
            let mut changed =
                wb(&mut runtime).read_state(|state| state.chat_editors[KEY].model.clone());
            changed.history_error = Some("历史请求失败".into());
            wb(&mut runtime).set_chat_editor_model(KEY, changed);
            runtime.synchronize();
            render(&mut runtime);
        }
        let key = if retry { "retry_history" } else { "new" };
        let (point, _) = action_point(&mut runtime, false, key);
        runtime.dispatch_event(&UiEvent::pointer_move(point));
        wb(&mut runtime).read_state(|state| {
            let actions = &state.chat_editors[KEY].transcript.workbench.actions;
            assert_eq!(actions.tooltip_action(), Some(key));
            let item = actions
                .header
                .accessible_actions()
                .into_iter()
                .find(|item| item.key == key)
                .unwrap();
            assert_eq!(
                item.tooltip,
                t(if retry {
                    "editor.ai_retry_history"
                } else {
                    "editor.ai_new_chat"
                })
            );
        });
        let commands = fresh_pointer(&mut runtime, false, key);
        let payload = inner(
            &commands,
            if retry {
                "ai/retry_history"
            } else {
                "ai/new_session"
            },
        );
        if !retry {
            assert_eq!(payload["draft"], original.draft);
        }
        assert_eq!(snapshot(&mut runtime, KEY), original);
        assert_eq!(other_authors(&mut runtime), others);
    }
}
